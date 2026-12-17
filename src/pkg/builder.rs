//! Deterministic builder for unsigned development `.pkg` packages.
//!
//! The builder packs a directory of files the user built themselves into one
//! `.pkg` container: a plaintext PKG header (the same fields
//! `ps4rs inspect-pkg` reads), a fixed-width entry table with a SHA-256 per
//! file, the file bodies, and a trailer digest over everything before it.
//! If `sce_sys/param.sfo` is missing it is generated from the package spec.
//!
//! Scope, stated plainly: this writes an **unsigned, unencrypted
//! development package**. It contains no Sony keys, performs no signing and
//! no DRM circumvention, so it is a packaging/staging artifact for homebrew
//! development — not a retail-installable package. Builds are deterministic:
//! entries are path-sorted, padding is zeroed and no timestamps are stored,
//! so the same input directory always produces the same bytes.

use super::content_id::{ContentId, DEFAULT_PUBLISHER};
use super::reader::{
    normalise_path, EntryInfo, ALIGNMENT, ENTRY_RECORD_LEN, HEADER_BLOCK_LEN,
    PKG_TYPE_UNSIGNED_DEV, TRAILER_LEN, TRAILER_MAGIC,
};
use crate::core::error::{Error, Result};
use crate::core::pkg::PKG_MAGIC;
use crate::core::title::TitleId;
use crate::formats::param_sfo::{ParamSfo, SfoValue};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Path of the generated metadata file inside every package.
pub const PARAM_SFO_PATH: &str = "sce_sys/param.sfo";
/// Path of the main executable a homebrew package is expected to carry.
pub const EBOOT_PATH: &str = "eboot.bin";

/// Metadata describing the package being built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSpec {
    /// Validated content ID stored in the header.
    pub content_id: ContentId,
    /// Human-readable title, written to `param.sfo` as `TITLE`.
    pub title: String,
    /// Application version in `NN.NN` form, e.g. `01.00`.
    pub app_version: String,
}

impl PackageSpec {
    /// Create a spec with the default publisher and a label derived from
    /// the title. Version defaults to `01.00`.
    pub fn new(title_id: &TitleId, title: &str) -> Result<Self> {
        Self::with_publisher(DEFAULT_PUBLISHER, title_id, title, title)
    }

    /// Create a spec with an explicit publisher code and label.
    pub fn with_publisher(
        publisher: &str,
        title_id: &TitleId,
        title: &str,
        label: &str,
    ) -> Result<Self> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::InvalidFormat("package title must not be empty".into()));
        }
        Ok(Self {
            content_id: ContentId::new(publisher, title_id, label)?,
            title: title.to_owned(),
            app_version: "01.00".to_owned(),
        })
    }

    /// Set the application version (`NN.NN`, e.g. `01.00` or `02.10`).
    pub fn with_app_version(mut self, version: &str) -> Result<Self> {
        let bytes = version.trim().as_bytes();
        let valid = bytes.len() == 5
            && bytes[..2].iter().all(u8::is_ascii_digit)
            && bytes[2] == b'.'
            && bytes[3..].iter().all(u8::is_ascii_digit);
        if !valid {
            return Err(Error::InvalidFormat(format!(
                "app version {version:?} must look like 01.00"
            )));
        }
        version.trim().clone_into(&mut self.app_version);
        Ok(self)
    }

    /// Title ID taken from the content ID.
    #[must_use]
    pub fn title_id(&self) -> TitleId {
        self.content_id.title_id()
    }

    /// `param.sfo` entries generated for this spec.
    #[must_use]
    pub fn param_sfo_entries(&self) -> Vec<(String, SfoValue)> {
        vec![
            ("APP_VER".to_owned(), SfoValue::Text(self.app_version.clone())),
            ("ATTRIBUTE".to_owned(), SfoValue::Integer(0)),
            ("CATEGORY".to_owned(), SfoValue::Text("gd".into())),
            ("TITLE".to_owned(), SfoValue::Text(self.title.clone())),
            ("TITLE_ID".to_owned(), SfoValue::Text(self.title_id().to_string())),
            ("VERSION".to_owned(), SfoValue::Text("01.00".into())),
        ]
    }
}

/// Summary of a finished build, suitable for printing to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildReport {
    /// Content ID written into the header.
    pub content_id: ContentId,
    /// Entries stored in the package, path-sorted.
    pub entries: Vec<EntryInfo>,
    /// Total package size in bytes, including header, tables and trailer.
    pub total_size: u64,
    /// SHA-256 of the complete package, lowercase hex.
    pub sha256: String,
    /// Non-fatal problems worth telling the user about.
    pub warnings: Vec<String>,
}

impl BuildReport {
    /// Number of files in the package.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.entries.len()
    }

    /// Total size of file bodies, excluding tables and padding.
    #[must_use]
    pub fn payload_size(&self) -> u64 {
        self.entries.iter().map(|entry| entry.size).sum()
    }
}

/// A built package: the bytes plus the report describing them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltPackage {
    /// Complete `.pkg` file contents.
    pub bytes: Vec<u8>,
    /// What was packed and any warnings raised while packing it.
    pub report: BuildReport,
}

/// Collects files and packs them into a package. See the module docs.
#[derive(Debug, Clone)]
pub struct PkgBuilder {
    spec: PackageSpec,
    files: BTreeMap<String, Vec<u8>>,
}

impl PkgBuilder {
    /// Start a package for `spec` with no files yet.
    #[must_use]
    pub fn new(spec: PackageSpec) -> Self {
        Self { spec, files: BTreeMap::new() }
    }

    /// The spec this builder was created with.
    #[must_use]
    pub fn spec(&self) -> &PackageSpec {
        &self.spec
    }

    /// Number of files queued so far (before generated files are added).
    #[must_use]
    pub fn queued_files(&self) -> usize {
        self.files.len()
    }

    /// Queue one in-memory file under a package-relative path.
    pub fn add_file(&mut self, path: &str, data: Vec<u8>) -> Result<&mut Self> {
        let path = normalise_path(path)?;
        if self.files.contains_key(&path) {
            return Err(Error::InvalidFormat(format!("duplicate package entry {path}")));
        }
        self.files.insert(path, data);
        Ok(self)
    }

    /// Queue every regular file under `root`, recursively.
    ///
    /// Paths are stored relative to `root` with `/` separators. Symlinks are
    /// rejected rather than followed, so a package cannot silently pull in
    /// files from outside the project directory. Returns how many files
    /// were queued by this call.
    pub fn add_directory(&mut self, root: &Path) -> Result<usize> {
        if !root.is_dir() {
            return Err(Error::InvalidFormat(format!("{} is not a directory", root.display())));
        }
        let mut found = Vec::new();
        for entry in walkdir::WalkDir::new(root).follow_links(false).sort_by_file_name() {
            let entry = entry.map_err(|err| Error::InvalidFormat(err.to_string()))?;
            if entry.file_type().is_symlink() {
                return Err(Error::InvalidFormat(format!(
                    "refusing to package symlink {}",
                    entry.path().display()
                )));
            }
            if entry.file_type().is_file() {
                let relative = entry
                    .path()
                    .strip_prefix(root)
                    .map_err(|_| Error::InvalidFormat("walk escaped the root".into()))?;
                found.push((relative.to_string_lossy().into_owned(), entry.path().to_owned()));
            }
        }
        if found.is_empty() {
            return Err(Error::InvalidFormat(format!("no files found under {}", root.display())));
        }
        let mut added = 0;
        for (relative, full) in found {
            self.add_file(&relative, std::fs::read(&full)?)?;
            added += 1;
        }
        Ok(added)
    }

    /// Pack everything queued into a deterministic `.pkg` byte string.
    pub fn build(mut self) -> Result<BuiltPackage> {
        let mut warnings = Vec::new();
        self.ensure_param_sfo(&mut warnings)?;
        if !self.files.contains_key(EBOOT_PATH) {
            warnings.push(format!(
                "no {EBOOT_PATH} in the package; a homebrew build normally provides one"
            ));
        }
        if !self.files.contains_key("sce_sys/icon0.png") {
            warnings.push("no sce_sys/icon0.png in the package".to_owned());
        }
        if self.files.is_empty() {
            return Err(Error::InvalidFormat("cannot build an empty package".into()));
        }

        // Layout: header block, entry table, name table, aligned bodies,
        // trailer. Everything is computed before writing so offsets in the
        // header and entry table are exact.
        let entry_table_offset = HEADER_BLOCK_LEN;
        let name_table_offset = entry_table_offset + self.files.len() * ENTRY_RECORD_LEN;
        let mut name_table = Vec::new();
        let mut name_offsets = Vec::with_capacity(self.files.len());
        for path in self.files.keys() {
            name_offsets.push(name_table.len());
            name_table.extend_from_slice(path.as_bytes());
        }
        let body_offset = align_up(name_table_offset + name_table.len());
        let mut cursor = body_offset;
        let mut placed: Vec<(String, usize, Vec<u8>)> = Vec::with_capacity(self.files.len());
        for (path, data) in std::mem::take(&mut self.files) {
            cursor = align_up(cursor);
            placed.push((path, cursor, data.clone()));
            cursor += data.len();
        }
        let trailer_offset = align_up(cursor);
        let total_size = trailer_offset + TRAILER_LEN;

        let mut out = vec![0_u8; total_size];
        write_header(
            &mut out,
            &self.spec,
            placed.len(),
            entry_table_offset,
            name_table_offset,
            name_table.len(),
            body_offset,
            trailer_offset - body_offset,
        )?;
        out[name_table_offset..name_table_offset + name_table.len()].copy_from_slice(&name_table);

        let mut entries = Vec::with_capacity(placed.len());
        for (index, (path, offset, data)) in placed.iter().enumerate() {
            let at = entry_table_offset + index * ENTRY_RECORD_LEN;
            put_u32(&mut out, at, to_u32(name_offsets[index], "name offset")?);
            put_u32(&mut out, at + 4, to_u32(path.len(), "name length")?);
            // Flags: bit 0 marks the generated/required metadata file.
            put_u32(&mut out, at + 8, u32::from(path == PARAM_SFO_PATH));
            put_u64(&mut out, at + 16, *offset as u64);
            put_u64(&mut out, at + 24, data.len() as u64);
            let digest = Sha256::digest(data);
            out[at + 32..at + 64].copy_from_slice(&digest);
            out[*offset..*offset + data.len()].copy_from_slice(data);
            entries.push(EntryInfo {
                path: path.clone(),
                offset: *offset as u64,
                size: data.len() as u64,
                sha256: hex::encode(digest),
            });
        }

        out[trailer_offset..trailer_offset + 16].copy_from_slice(TRAILER_MAGIC);
        let trailer_digest = Sha256::digest(&out[..trailer_offset]);
        out[trailer_offset + 16..].copy_from_slice(&trailer_digest);

        let report = BuildReport {
            content_id: self.spec.content_id.clone(),
            entries,
            total_size: total_size as u64,
            sha256: hex::encode(Sha256::digest(&out)),
            warnings,
        };
        // A package we cannot verify ourselves must never leave the builder.
        super::reader::verify_package(&out)?;
        Ok(BuiltPackage { bytes: out, report })
    }

    /// Generate `sce_sys/param.sfo` when missing; validate it when present.
    fn ensure_param_sfo(&mut self, warnings: &mut Vec<String>) -> Result<()> {
        match self.files.get(PARAM_SFO_PATH) {
            None => {
                let sfo = ParamSfo::build(&self.spec.param_sfo_entries())?;
                self.files.insert(PARAM_SFO_PATH.to_owned(), sfo);
                warnings.push(format!("generated {PARAM_SFO_PATH} from the package spec"));
                Ok(())
            }
            Some(existing) => {
                let parsed = ParamSfo::parse(existing)?;
                if let Some(found) = parsed.get_text("TITLE_ID") {
                    if found != self.spec.title_id().to_string() {
                        return Err(Error::InvalidFormat(format!(
                            "{PARAM_SFO_PATH} TITLE_ID {found} does not match package title {}",
                            self.spec.title_id()
                        )));
                    }
                } else {
                    warnings.push(format!("{PARAM_SFO_PATH} has no TITLE_ID entry"));
                }
                Ok(())
            }
        }
    }
}

fn align_up(value: usize) -> usize {
    value.div_ceil(ALIGNMENT) * ALIGNMENT
}

fn to_u32(value: usize, what: &str) -> Result<u32> {
    u32::try_from(value).map_err(|_| Error::InvalidFormat(format!("{what} is too large")))
}

fn put_u32(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

fn put_u64(out: &mut [u8], offset: usize, value: u64) {
    out[offset..offset + 8].copy_from_slice(&value.to_be_bytes());
}

#[allow(clippy::too_many_arguments)]
fn write_header(
    out: &mut [u8],
    spec: &PackageSpec,
    file_count: usize,
    entry_table_offset: usize,
    name_table_offset: usize,
    name_table_len: usize,
    body_offset: usize,
    body_size: usize,
) -> Result<()> {
    out[..4].copy_from_slice(&PKG_MAGIC);
    put_u32(out, 0x04, PKG_TYPE_UNSIGNED_DEV);
    put_u32(out, 0x0c, to_u32(file_count, "file count")?);
    put_u32(out, 0x10, to_u32(file_count, "entry count")?);
    put_u32(out, 0x14, to_u32(name_table_offset, "name table offset")?);
    put_u32(out, 0x18, to_u32(entry_table_offset, "entry table offset")?);
    put_u32(out, 0x1c, to_u32(name_table_len, "name table size")?);
    put_u64(out, 0x20, body_offset as u64);
    put_u64(out, 0x28, body_size as u64);
    put_u64(out, 0x30, out.len() as u64);
    put_u64(out, 0x38, HEADER_BLOCK_LEN as u64);
    let id = spec.content_id.as_bytes();
    out[0x40..0x40 + id.len()].copy_from_slice(id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{PackageSpec, PkgBuilder, PARAM_SFO_PATH};
    use crate::core::pkg::PkgHeader;
    use crate::core::title::TitleId;
    use crate::formats::param_sfo::ParamSfo;
    use crate::pkg::reader::{entry_bytes, verify_package};

    fn spec() -> PackageSpec {
        PackageSpec::new(&TitleId::parse("CUSA12345").unwrap(), "My Homebrew")
            .unwrap()
            .with_app_version("01.00")
            .unwrap()
    }

    fn sample() -> PkgBuilder {
        let mut builder = PkgBuilder::new(spec());
        builder.add_file("eboot.bin", b"\x7fELF fake homebrew".to_vec()).unwrap();
        builder.add_file("sce_sys/icon0.png", b"png".to_vec()).unwrap();
        builder.add_file("data/level1.txt", b"hello".to_vec()).unwrap();
        builder
    }

    #[test]
    fn builds_verifiable_deterministic_package() {
        let first = sample().build().unwrap();
        let second = sample().build().unwrap();
        assert_eq!(first.bytes, second.bytes, "same input must give same bytes");
        assert_eq!(first.report.file_count(), 4, "param.sfo is generated");
        assert_eq!(usize::try_from(first.report.total_size).unwrap(), first.bytes.len());
        assert!(first.report.warnings.iter().any(|w| w.contains("generated")));

        let header = PkgHeader::parse(&first.bytes).unwrap();
        assert_eq!(header.file_count, 4);
        assert_eq!(header.content_id, "EP0001-CUSA12345_00-MY_HOMEBREW00000");
        assert_eq!(header.title_id().unwrap().to_string(), "CUSA12345");

        let contents = verify_package(&first.bytes).unwrap();
        let paths: Vec<&str> = contents.entries.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["data/level1.txt", "eboot.bin", "sce_sys/icon0.png", PARAM_SFO_PATH]);
        let sfo_entry = contents.entry(PARAM_SFO_PATH).unwrap();
        let sfo = ParamSfo::parse(entry_bytes(&first.bytes, sfo_entry).unwrap()).unwrap();
        assert_eq!(sfo.get_text("TITLE"), Some("My Homebrew"));
        assert_eq!(sfo.get_text("TITLE_ID"), Some("CUSA12345"));
    }

    #[test]
    fn tampering_is_detected() {
        let mut built = sample().build().unwrap();
        let contents = verify_package(&built.bytes).unwrap();
        let eboot = contents.entry("eboot.bin").unwrap().clone();
        built.bytes[usize::try_from(eboot.offset).unwrap()] ^= 0xff;
        assert!(verify_package(&built.bytes).is_err());
    }

    #[test]
    fn rejects_duplicates_unsafe_paths_and_bad_specs() {
        let mut builder = PkgBuilder::new(spec());
        builder.add_file("eboot.bin", vec![1]).unwrap();
        assert!(builder.add_file("eboot.bin", vec![2]).is_err());
        assert!(builder.add_file("../escape", vec![3]).is_err());
        assert!(spec().with_app_version("1.0").is_err());
        assert!(PackageSpec::new(&TitleId::parse("CUSA12345").unwrap(), "  ").is_err());
    }

    #[test]
    fn existing_param_sfo_must_match_title() {
        let other = PackageSpec::new(&TitleId::parse("CUSA99999").unwrap(), "Other").unwrap();
        let sfo = ParamSfo::build(&other.param_sfo_entries()).unwrap();
        let mut builder = PkgBuilder::new(spec());
        builder.add_file(PARAM_SFO_PATH, sfo).unwrap();
        assert!(builder.build().is_err());
    }

    #[test]
    fn add_directory_packs_recursively() {
        let dir = std::env::temp_dir().join(format!("ps4rs-pkg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sce_sys")).unwrap();
        std::fs::write(dir.join("eboot.bin"), b"elf").unwrap();
        std::fs::write(dir.join("sce_sys/icon0.png"), b"png").unwrap();
        let mut builder = PkgBuilder::new(spec());
        assert_eq!(builder.add_directory(&dir).unwrap(), 2);
        let built = builder.build().unwrap();
        assert_eq!(built.report.file_count(), 3);
        verify_package(&built.bytes).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
