//! Planning work before doing it: jobs with priorities and
//! dependencies, ordered into batches with size and time estimates.
//!
//! A plan is a description, not an executor — building one never
//! installs, copies or deletes anything.

pub mod job;
pub mod schedule;

pub use job::{retry_backoff_seconds, Job, JobKind, JobState};
pub use schedule::Plan;
