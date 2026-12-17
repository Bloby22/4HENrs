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
    pkg create <dir> <out.pkg> --title-id <CUSA12345> --name <title>
                                      Build an unsigned dev .pkg from a directory
                                      [--version 01.00] [--publisher EP0001]
                                      [--label LABEL] [--force]
    pkg list <file.pkg>               List files stored in a package
    pkg verify <file.pkg>             Verify package digests and structure
    inspect-sfo <file>                Show param.sfo metadata entries
    manifest create <dir> <out>       Checksum a backup directory
    manifest verify <dir> <manifest>  Verify a backup directory
    backup list <dir>                 List save-backup manifests, newest first
    backup rotate <dir> <keep>        Show which backups keeping N would prune
    manifest diff <old> <new>         Diff two backup manifests
    inventory scan <dir>              Summarise a library folder by kind/title
    inventory duplicates <dir>        Find exact duplicate files (report only)
    inventory json <dir>              Library inventory as JSON
    catalog build <dir> <out.json>    Build a searchable library catalog
    catalog search <file> <query>     Ranked search over a catalog
    catalog stats <file>              Catalog totals and completeness
    plan from-catalog <file>          Install plan from a catalog (dry run)
                                      [--mbps N] [--verify]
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
            "pkg create",
            "pkg verify",
            "catalog build",
            "catalog search",
            "plan from-catalog",
        ] {
            assert!(HELP.contains(command), "help is missing {command}");
        }
    }
}
