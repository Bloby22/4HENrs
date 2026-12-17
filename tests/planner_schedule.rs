//! Tests for `ps4rs::planner::schedule`, moved out of `src/`.

use ps4rs::catalog::Catalog;
use ps4rs::catalog::CatalogEntry;
use ps4rs::inventory::FileKind;
use ps4rs::planner::job::{Job, JobKind, JobState};
use ps4rs::planner::schedule::*;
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
    assert!(Plan::build(vec![job("a", JobKind::Custom, 1), job("a", JobKind::Custom, 2)]).is_err());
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
