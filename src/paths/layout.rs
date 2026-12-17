//! Standard folder layout for a ps4rs backup/export directory.

use crate::core::title::TitleId;
use std::path::PathBuf;

/// Kind of data stored in the backup layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
    /// Save-game backups.
    Saves,
    /// Trophy lists.
    Trophies,
    /// Screenshots and captures.
    Media,
    /// Configuration exports.
    Config,
}

impl BackupKind {
    /// Folder name for this kind inside the backup root.
    #[must_use]
    pub fn folder(self) -> &'static str {
        match self {
            Self::Saves => "saves",
            Self::Trophies => "trophies",
            Self::Media => "media",
            Self::Config => "config",
        }
    }
}

/// Relative directory for one title's data, e.g. `saves/CUSA12345`.
#[must_use]
pub fn backup_dir(kind: BackupKind, title: &TitleId) -> PathBuf {
    PathBuf::from(kind.folder()).join(title.to_string())
}

/// Relative directory holding every title of one kind, e.g. `saves`.
#[must_use]
pub fn kind_dir(kind: BackupKind) -> PathBuf {
    PathBuf::from(kind.folder())
}

#[cfg(test)]
mod tests {
    use super::{backup_dir, kind_dir, BackupKind};
    use crate::core::title::TitleId;
    use std::path::PathBuf;

    #[test]
    fn builds_layout_paths() {
        let title = TitleId::parse("CUSA12345").unwrap();
        assert_eq!(backup_dir(BackupKind::Saves, &title), PathBuf::from("saves").join("CUSA12345"));
        assert_eq!(kind_dir(BackupKind::Media), PathBuf::from("media"));
    }
}
