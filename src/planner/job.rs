//! A unit of planned work (install, backup, verify, ...) with a size,
//! a priority and dependencies on other jobs. Planning only: nothing
//! here executes a job or touches a console.

use crate::core::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// What a planned job would do when eventually run by hand or by a
/// future executor. The planner itself never runs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    /// Install a package the user already has.
    Install,
    /// Copy save data into a backup.
    Backup,
    /// Verify checksums against a manifest.
    Verify,
    /// Build an unsigned development package.
    Package,
    /// Anything else.
    Custom,
}

impl JobKind {
    /// Stable lowercase label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Backup => "backup",
            Self::Verify => "verify",
            Self::Package => "package",
            Self::Custom => "custom",
        }
    }

    /// Default priority weight: backups before installs, verification
    /// last. Higher runs earlier within the same dependency level.
    #[must_use]
    pub const fn default_priority(self) -> i32 {
        match self {
            Self::Backup => 30,
            Self::Install => 20,
            Self::Package => 15,
            Self::Custom => 10,
            Self::Verify => 5,
        }
    }
}

impl fmt::Display for JobKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for JobKind {
    type Err = Error;

    fn from_str(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "install" => Ok(Self::Install),
            "backup" => Ok(Self::Backup),
            "verify" => Ok(Self::Verify),
            "package" => Ok(Self::Package),
            "custom" => Ok(Self::Custom),
            other => Err(Error::InvalidFormat(format!(
                "unknown job kind {other:?} (install|backup|verify|package|custom)"
            ))),
        }
    }
}

/// Lifecycle state a job can be in while a plan is being followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    /// Waiting for dependencies or its turn.
    Pending,
    /// Dependencies met; may run now.
    Ready,
    /// Currently running (tracked by the caller, not the planner).
    Running,
    /// Finished successfully.
    Done,
    /// Finished with an error; may be retried.
    Failed,
    /// Deliberately skipped.
    Skipped,
}

impl JobState {
    /// Whether the job no longer needs to run.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Skipped)
    }

    /// Stable lowercase label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }
}

/// One planned job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    /// Unique id within a plan (slug form).
    pub id: String,
    /// What the job would do.
    pub kind: JobKind,
    /// Human-readable title.
    pub title: String,
    /// Bytes the job would move or process; drives ETA estimates.
    pub size: u64,
    /// Higher runs earlier within a dependency level.
    pub priority: i32,
    /// Ids of jobs that must finish first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    /// How many times the job may be retried after a failure.
    #[serde(default)]
    pub max_retries: u32,
    /// Current state.
    #[serde(default = "default_state")]
    pub state: JobState,
}

const fn default_state() -> JobState {
    JobState::Pending
}

impl Job {
    /// Create a pending job with the kind's default priority.
    pub fn new(
        id: impl Into<String>,
        kind: JobKind,
        title: impl Into<String>,
        size: u64,
    ) -> Result<Self> {
        let id = crate::text::slug::slugify(&id.into());
        if id.is_empty() {
            return Err(Error::InvalidFormat("job id must not be empty".into()));
        }
        let title = title.into();
        if title.trim().is_empty() {
            return Err(Error::InvalidFormat("job title must not be empty".into()));
        }
        Ok(Self {
            id,
            kind,
            title,
            size,
            priority: kind.default_priority(),
            depends_on: Vec::new(),
            max_retries: 0,
            state: JobState::Pending,
        })
    }

    /// Builder: set an explicit priority.
    #[must_use]
    pub const fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Builder: depend on another job id (slugified, de-duplicated).
    #[must_use]
    pub fn depends_on(mut self, other: &str) -> Self {
        let other = crate::text::slug::slugify(other);
        if !other.is_empty() && other != self.id && !self.depends_on.contains(&other) {
            self.depends_on.push(other);
            self.depends_on.sort();
        }
        self
    }

    /// Builder: allow up to `retries` retries after a failure.
    #[must_use]
    pub const fn with_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Estimated seconds at `bytes_per_second` throughput. A zero
    /// throughput yields `None` rather than a bogus estimate.
    #[must_use]
    pub fn eta_seconds(&self, bytes_per_second: u64) -> Option<u64> {
        if bytes_per_second == 0 {
            return None;
        }
        Some(self.size.div_ceil(bytes_per_second))
    }
}

/// Exponential backoff before retry number `attempt` (1-based), capped
/// at five minutes: 5s, 10s, 20s, 40s, ... Pure arithmetic for display
/// and for a future executor; nothing sleeps here.
#[must_use]
pub fn retry_backoff_seconds(attempt: u32) -> u64 {
    if attempt == 0 {
        return 0;
    }
    let shift = (attempt - 1).min(6);
    (5_u64 << shift).min(300)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_parse_and_prioritise() {
        assert_eq!("install".parse::<JobKind>().unwrap(), JobKind::Install);
        assert!("nope".parse::<JobKind>().is_err());
        assert!(JobKind::Backup.default_priority() > JobKind::Verify.default_priority());
        assert_eq!(JobKind::Package.label(), "package");
    }

    #[test]
    fn job_builder_normalises() {
        let job = Job::new("Install Game!", JobKind::Install, "Game", 1024)
            .unwrap()
            .depends_on("Backup Saves")
            .depends_on("backup-saves")
            .depends_on("install-game")
            .with_retries(3);
        assert_eq!(job.id, "install-game");
        assert_eq!(job.depends_on, ["backup-saves"]);
        assert_eq!(job.max_retries, 3);
        assert_eq!(job.state, JobState::Pending);
        assert!(Job::new("", JobKind::Custom, "x", 0).is_err());
        assert!(Job::new("x", JobKind::Custom, " ", 0).is_err());
    }

    #[test]
    fn eta_and_backoff() {
        let job = Job::new("a", JobKind::Install, "A", 1000).unwrap();
        assert_eq!(job.eta_seconds(300), Some(4));
        assert_eq!(job.eta_seconds(0), None);
        assert_eq!(retry_backoff_seconds(0), 0);
        assert_eq!(retry_backoff_seconds(1), 5);
        assert_eq!(retry_backoff_seconds(3), 20);
        assert_eq!(retry_backoff_seconds(99), 300);
        assert!(JobState::Done.is_terminal());
        assert!(!JobState::Failed.is_terminal());
    }
}
