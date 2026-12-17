//! Tests for `ps4rs::planner::job`, moved out of `src/`.

use ps4rs::planner::job::*;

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
