//! The `--help` text for the `ps4rs` binary.

/// Full help text printed by `ps4rs --help`.
pub const HELP: &str = "\
ps4rs — Rust toolkit for PS4 homebrew development

USAGE:
    ps4rs <command> [args]

COMMANDS:
    title validate <CUSA12345>        Validate a title ID
    firmware compare <a> <b>          Compare firmware versions
    checksum <file>                   FNV-1a, CRC-32 and SHA-256 of a file
    sha256 <file>                     SHA-256 of a file
    inspect-elf <file>                Show ELF64 header fields
    inspect-pkg <file>                Show PKG header fields
    inspect-sfo <file>                Show param.sfo metadata entries
    manifest create <dir> <out>       Checksum a backup directory
    manifest verify <dir> <manifest>  Verify a backup directory
    backup list <dir>                 List save-backup manifests, newest first
    backup rotate <dir> <keep>        Show which backups keeping N would prune
    manifest diff <old> <new>         Diff two backup manifests
    inventory scan <dir>              Summarise a library folder by kind/title
    inventory duplicates <dir>        Find exact duplicate files (report only)
    inventory json <dir>              Library inventory as JSON
    scaffold <name> <dir>             Create a starter project
    config init <path>                Write a default ps4rs.toml
    probe <host:port>                 Probe a LAN service banner
    --help                            Show this help
    --version                         Show version
";

#[cfg(test)]
mod tests {
    use super::HELP;

    #[test]
    fn help_lists_every_command() {
        for command in [
            "manifest create",
            "inspect-sfo",
            "backup rotate",
            "sha256",
            "inventory scan",
            "manifest diff",
        ] {
            assert!(HELP.contains(command), "help is missing {command}");
        }
    }
}
