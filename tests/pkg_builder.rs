//! Tests for `ps4rs::pkg::builder`, moved out of `src/`.

use ps4rs::core::pkg::PkgHeader;
use ps4rs::core::title::TitleId;
use ps4rs::formats::param_sfo::ParamSfo;
use ps4rs::pkg::builder::{PackageSpec, PkgBuilder, PARAM_SFO_PATH};
use ps4rs::pkg::reader::{entry_bytes, verify_package};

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
