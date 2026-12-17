//! Tests for `ps4rs::cli::help`, moved out of `src/`.

use ps4rs::cli::help::HELP;

#[test]
fn help_lists_every_command() {
    for command in [
        "manifest create",
        "inspect-sfo",
        "backup rotate",
        "sha256",
        "inventory scan",
        "manifest diff",
        "pkg create",
        "pkg verify",
        "catalog build",
        "catalog search",
        "plan from-catalog",
    ] {
        assert!(HELP.contains(command), "help is missing {command}");
    }
}
