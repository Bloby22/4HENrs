//! Rendering an [`Inventory`] as plain text for humans or JSON for
//! scripts. Both renderers are pure functions of the scan result.

use super::scan::{DuplicateGroup, Inventory};
use crate::core::error::{Error, Result};
use crate::util::size::human_bytes;
use serde::Serialize;
use std::fmt::Write as _;

/// Human-readable inventory summary: totals, per-kind breakdown,
/// per-title bytes and the largest files.
#[must_use]
pub fn render_text(inventory: &Inventory) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "inventory of {}", inventory.root.display());
    let _ = writeln!(
        out,
        "{} file(s), {} total",
        inventory.file_count(),
        human_bytes(inventory.total_bytes())
    );
    for (kind, stats) in inventory.by_kind() {
        let _ = writeln!(
            out,
            "{:<12} {:>4} file(s)  {:>10}  ({:.1}%)",
            kind.label(),
            stats.files,
            human_bytes(stats.bytes),
            inventory.kind_share_percent(kind)
        );
    }
    let titles = inventory.bytes_by_title();
    if !titles.is_empty() {
        let _ = writeln!(out, "by title:");
        for (title, bytes) in &titles {
            let _ = writeln!(out, "  {title}  {}", human_bytes(*bytes));
        }
    }
    let largest = inventory.largest(5);
    if !largest.is_empty() {
        let _ = writeln!(out, "largest files:");
        for entry in largest {
            let _ = writeln!(out, "  {:>10}  {}", human_bytes(entry.size), entry.path.display());
        }
    }
    out
}

/// Human-readable duplicate report. Empty input renders as one line.
#[must_use]
pub fn render_duplicates(groups: &[DuplicateGroup]) -> String {
    if groups.is_empty() {
        return "no exact duplicates found\n".to_owned();
    }
    let mut out = String::new();
    let reclaimable: u64 = groups.iter().map(DuplicateGroup::reclaimable_bytes).sum();
    let _ = writeln!(
        out,
        "{} duplicate group(s), {} reclaimable by keeping one copy each",
        groups.len(),
        human_bytes(reclaimable)
    );
    for group in groups {
        let _ = writeln!(
            out,
            "{} x {} ({})",
            group.paths.len(),
            human_bytes(group.size),
            &group.sha256[..12]
        );
        for path in &group.paths {
            let _ = writeln!(out, "  {}", path.display());
        }
    }
    out
}

#[derive(Serialize)]
struct JsonEntry {
    path: String,
    kind: &'static str,
    size: u64,
    title: Option<String>,
}

#[derive(Serialize)]
struct JsonKind {
    kind: &'static str,
    files: usize,
    bytes: u64,
}

#[derive(Serialize)]
struct JsonInventory {
    root: String,
    files: usize,
    total_bytes: u64,
    by_kind: Vec<JsonKind>,
    entries: Vec<JsonEntry>,
}

/// Machine-readable inventory as pretty JSON.
pub fn render_json(inventory: &Inventory) -> Result<String> {
    let report = JsonInventory {
        root: inventory.root.display().to_string(),
        files: inventory.file_count(),
        total_bytes: inventory.total_bytes(),
        by_kind: inventory
            .by_kind()
            .into_iter()
            .map(|(kind, stats)| JsonKind {
                kind: kind.label(),
                files: stats.files,
                bytes: stats.bytes,
            })
            .collect(),
        entries: inventory
            .entries
            .iter()
            .map(|entry| JsonEntry {
                path: entry.path.display().to_string(),
                kind: entry.kind.label(),
                size: entry.size,
                title: entry.title.as_ref().map(ToString::to_string),
            })
            .collect(),
    };
    serde_json::to_string_pretty(&report)
        .map_err(|err| Error::InvalidFormat(format!("json report failed: {err}")))
}

#[cfg(test)]
mod tests {
    use super::{render_duplicates, render_json, render_text};
    use crate::inventory::scan::{scan, DuplicateGroup};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn renders_text_and_json() {
        let root = std::env::temp_dir().join(format!("ps4rs-rep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("CUSA12345.pkg"), vec![1_u8; 2048]).unwrap();

        let inventory = scan(&root).unwrap();
        let text = render_text(&inventory);
        assert!(text.contains("1 file(s)"), "{text}");
        assert!(text.contains("package"), "{text}");
        assert!(text.contains("CUSA12345"), "{text}");

        let json = render_json(&inventory).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["files"], 1);
        assert_eq!(value["total_bytes"], 2048);
        assert_eq!(value["entries"][0]["kind"], "package");
        assert_eq!(value["entries"][0]["title"], "CUSA12345");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn renders_duplicate_groups() {
        assert!(render_duplicates(&[]).contains("no exact duplicates"));
        let group = DuplicateGroup {
            sha256: "a".repeat(64),
            size: 1024,
            paths: vec![PathBuf::from("a.pkg"), PathBuf::from("b.pkg")],
        };
        let text = render_duplicates(&[group]);
        assert!(text.contains("1 duplicate group(s)"), "{text}");
        assert!(text.contains("a.pkg"), "{text}");
    }
}
