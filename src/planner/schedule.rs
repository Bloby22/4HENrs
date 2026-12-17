//! Turning a set of [`Job`]s into an ordered, batched plan: validate
//! the dependency graph, topologically sort it (priority first within
//! each level), split it into capacity-sized batches and estimate how
//! long the whole plan would take at a given throughput.

use super::job::{Job, JobKind, JobState};
use crate::catalog::Catalog;
use crate::core::error::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// A validated, ordered plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Jobs in execution order (dependencies always come first).
    pub jobs: Vec<Job>,
}

impl Plan {
    /// Validate `jobs` and order them.
    ///
    /// Rejects duplicate ids, dependencies on unknown jobs and
    /// dependency cycles. Ordering is a level-by-level topological
    /// sort: within a level, higher priority first, then smaller jobs
    /// first (quick wins), then id for determinism.
    pub fn build(jobs: Vec<Job>) -> Result<Self> {
        let mut by_id: BTreeMap<String, Job> = BTreeMap::new();
        for job in jobs {
            if by_id.insert(job.id.clone(), job).is_some() {
                return Err(Error::InvalidFormat("duplicate job id in plan".into()));
            }
        }
        for job in by_id.values() {
            for dep in &job.depends_on {
                if !by_id.contains_key(dep) {
                    return Err(Error::InvalidFormat(format!(
                        "job {:?} depends on unknown job {dep:?}",
                        job.id
                    )));
                }
            }
        }
        let mut done: BTreeSet<String> = BTreeSet::new();
        let mut ordered: Vec<Job> = Vec::with_capacity(by_id.len());
        while ordered.len() < by_id.len() {
            let mut level: Vec<&Job> = by_id
                .values()
                .filter(|job| !done.contains(&job.id))
                .filter(|job| job.depends_on.iter().all(|dep| done.contains(dep)))
                .collect();
            if level.is_empty() {
                let stuck: Vec<&str> =
                    by_id.keys().filter(|id| !done.contains(*id)).map(String::as_str).collect();
                return Err(Error::InvalidFormat(format!(
                    "dependency cycle involving: {}",
                    stuck.join(", ")
                )));
            }
            level.sort_by(|a, b| {
                b.priority
                    .cmp(&a.priority)
                    .then_with(|| a.size.cmp(&b.size))
                    .then_with(|| a.id.cmp(&b.id))
            });
            for job in level {
                done.insert(job.id.clone());
                ordered.push(job.clone());
            }
        }
        Ok(Self { jobs: ordered })
    }

    /// Build an install plan from a catalog: one job per installable
    /// entry, smallest first within the install priority, each followed
    /// by nothing (verification is a separate, opt-in job).
    #[must_use]
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let jobs: Vec<Job> = catalog
            .entries
            .iter()
            .filter(|entry| entry.is_installable())
            .filter_map(|entry| {
                Job::new(
                    format!("install-{}", entry.id),
                    JobKind::Install,
                    entry.name.clone(),
                    entry.size,
                )
                .ok()
            })
            .collect();
        // Catalog ids are unique, so job ids are too and there are no
        // dependencies: build cannot fail here.
        Self::build(jobs).unwrap_or(Self { jobs: Vec::new() })
    }

    /// Append a verify job depending on every job currently in the plan.
    pub fn add_verify_all(&mut self) -> Result<()> {
        if self.jobs.iter().any(|j| j.id == "verify-all") {
            return Err(Error::InvalidFormat("plan already has a verify-all job".into()));
        }
        let total = self.total_size();
        let mut verify = Job::new("verify-all", JobKind::Verify, "Verify everything", total)?;
        for job in &self.jobs {
            verify = verify.depends_on(&job.id);
        }
        let mut jobs = std::mem::take(&mut self.jobs);
        jobs.push(verify);
        *self = Self::build(jobs)?;
        Ok(())
    }

    /// Total bytes across all jobs, saturating.
    #[must_use]
    pub fn total_size(&self) -> u64 {
        self.jobs.iter().fold(0_u64, |acc, j| acc.saturating_add(j.size))
    }

    /// Estimated total seconds at `bytes_per_second`, if meaningful.
    #[must_use]
    pub fn eta_seconds(&self, bytes_per_second: u64) -> Option<u64> {
        if bytes_per_second == 0 {
            return None;
        }
        Some(self.total_size().div_ceil(bytes_per_second))
    }

    /// Split the ordered jobs into batches whose combined size stays
    /// within `capacity` bytes (a single oversized job gets its own
    /// batch). A capacity of 0 means one job per batch.
    #[must_use]
    pub fn batches(&self, capacity: u64) -> Vec<Vec<&Job>> {
        let mut batches: Vec<Vec<&Job>> = Vec::new();
        let mut current: Vec<&Job> = Vec::new();
        let mut current_size = 0_u64;
        for job in &self.jobs {
            let would_overflow = !current.is_empty()
                && (capacity == 0 || current_size.saturating_add(job.size) > capacity);
            if would_overflow {
                batches.push(std::mem::take(&mut current));
                current_size = 0;
            }
            current_size = current_size.saturating_add(job.size);
            current.push(job);
        }
        if !current.is_empty() {
            batches.push(current);
        }
        batches
    }

    /// Jobs whose dependencies are all done/skipped and which have not
    /// run yet, in plan order.
    #[must_use]
    pub fn ready(&self) -> Vec<&Job> {
        let finished: BTreeSet<&str> =
            self.jobs.iter().filter(|j| j.state.is_terminal()).map(|j| j.id.as_str()).collect();
        self.jobs
            .iter()
            .filter(|j| matches!(j.state, JobState::Pending | JobState::Ready))
            .filter(|j| j.depends_on.iter().all(|dep| finished.contains(dep.as_str())))
            .collect()
    }

    /// Mark a job's state by id. Returns false for an unknown id.
    pub fn set_state(&mut self, id: &str, state: JobState) -> bool {
        match self.jobs.iter_mut().find(|j| j.id == id) {
            Some(job) => {
                job.state = state;
                true
            }
            None => false,
        }
    }

    /// Fraction of jobs in a terminal state, 0.0..=1.0.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn progress(&self) -> f64 {
        if self.jobs.is_empty() {
            return 1.0;
        }
        let done = self.jobs.iter().filter(|j| j.state.is_terminal()).count();
        done as f64 / self.jobs.len() as f64
    }

    /// Render the plan as text: one line per job plus totals and,
    /// when a throughput is given, an ETA.
    #[must_use]
    pub fn render(&self, bytes_per_second: Option<u64>) -> String {
        let human = crate::util::size::human_bytes;
        if self.jobs.is_empty() {
            return "plan is empty\n".to_owned();
        }
        let mut out = String::new();
        for (index, job) in self.jobs.iter().enumerate() {
            let deps = if job.depends_on.is_empty() {
                String::new()
            } else {
                format!(" after {}", job.depends_on.join(","))
            };
            let _ = writeln!(
                out,
                "{:>3}. [{:<7}] {:<40} {:>10}{}",
                index + 1,
                job.kind.label(),
                crate::text::truncate::truncate_chars(&job.title, 40),
                human(job.size),
                deps
            );
        }
        let _ = write!(out, "{} job(s), {} total", self.jobs.len(), human(self.total_size()));
        if let Some(eta) = bytes_per_second.and_then(|bps| self.eta_seconds(bps)) {
            let _ = write!(out, ", eta {}", crate::time::duration::format_duration(eta));
        }
        out.push('\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CatalogEntry;
    use crate::inventory::FileKind;
    use std::path::PathBuf;

    fn job(id: &str, kind: JobKind, size: u64) -> Job {
        Job::new(id, kind, id, size).unwrap()
    }

    #[test]
    fn orders_by_dependency_then_priority_then_size() {
        let plan = Plan::build(vec![
            job("verify", JobKind::Verify, 10).depends_on("install"),
            job("install", JobKind::Install, 100),
            job("backup", JobKind::Backup, 50),
            job("small", JobKind::Install, 5),
        ])
        .unwrap();
        let ids: Vec<&str> = plan.jobs.iter().map(|j| j.id.as_str()).collect();
        assert_eq!(ids, ["backup", "small", "install", "verify"]);
    }

    #[test]
    fn rejects_duplicates_unknown_deps_and_cycles() {
        assert!(
            Plan::build(vec![job("a", JobKind::Custom, 1), job("a", JobKind::Custom, 2)]).is_err()
        );
        assert!(Plan::build(vec![job("a", JobKind::Custom, 1).depends_on("ghost")]).is_err());
        let cyclic = vec![
            job("a", JobKind::Custom, 1).depends_on("b"),
            job("b", JobKind::Custom, 1).depends_on("a"),
        ];
        let err = Plan::build(cyclic).unwrap_err().to_string();
        assert!(err.contains("cycle"), "{err}");
    }

    #[test]
    fn batches_respect_capacity() {
        let plan = Plan::build(vec![
            job("a", JobKind::Install, 60),
            job("b", JobKind::Install, 60),
            job("c", JobKind::Install, 10),
        ])
        .unwrap();
        let batches = plan.batches(100);
        assert_eq!(batches.len(), 2);
        assert_eq!(plan.batches(0).len(), 3);
        assert_eq!(plan.batches(u64::MAX).len(), 1);
    }

    #[test]
    fn ready_progress_and_eta() {
        let mut plan = Plan::build(vec![
            job("install", JobKind::Install, 1000),
            job("verify", JobKind::Verify, 1000).depends_on("install"),
        ])
        .unwrap();
        assert_eq!(plan.ready().len(), 1);
        assert!(plan.set_state("install", JobState::Done));
        assert!(!plan.set_state("ghost", JobState::Done));
        assert_eq!(plan.ready()[0].id, "verify");
        assert!((plan.progress() - 0.5).abs() < f64::EPSILON);
        assert_eq!(plan.eta_seconds(500), Some(4));
        assert_eq!(plan.eta_seconds(0), None);
        assert!(plan.render(Some(500)).contains("eta"));
    }

    #[test]
    fn plan_from_catalog_and_verify_all() {
        let mut catalog = Catalog::new();
        catalog.entries.push(
            CatalogEntry::new(
                "Game",
                Some("CUSA12345"),
                FileKind::Package,
                10,
                PathBuf::from("/g.pkg"),
            )
            .unwrap(),
        );
        catalog.entries.push(
            CatalogEntry::new("Notes", None, FileKind::Other, 5, PathBuf::from("/n.txt")).unwrap(),
        );
        catalog.normalise();
        let mut plan = Plan::from_catalog(&catalog);
        assert_eq!(plan.jobs.len(), 1);
        plan.add_verify_all().unwrap();
        assert_eq!(plan.jobs.len(), 2);
        assert_eq!(plan.jobs[1].depends_on, ["install-cusa12345"]);
        assert!(plan.add_verify_all().is_err());
    }
}
