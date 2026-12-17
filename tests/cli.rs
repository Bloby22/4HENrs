//! Smoke tests driving the real `ps4rs` binary.

use std::process::Command;

fn ps4rs(args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ps4rs")).args(args).output().expect("run ps4rs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    (output.status.success(), text)
}

#[test]
fn help_and_version() {
    let (ok, text) = ps4rs(&["--help"]);
    assert!(ok && text.contains("manifest create"));
    let (ok, text) = ps4rs(&["--version"]);
    assert!(ok && text.contains("ps4rs"));
}

#[test]
fn title_and_firmware_commands() {
    let (ok, text) = ps4rs(&["title", "validate", "cusa12345"]);
    assert!(ok && text.contains("CUSA12345"));
    let (ok, _) = ps4rs(&["title", "validate", "nope"]);
    assert!(!ok);
    let (ok, text) = ps4rs(&["firmware", "compare", "9.00", "11.00"]);
    assert!(ok && text.contains("older than"));
}

#[test]
fn scaffold_and_manifest_commands() {
    let dir = std::env::temp_dir().join(format!("ps4rs-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let project = dir.join("demo");
    let (ok, _) = ps4rs(&["scaffold", "demo", project.to_str().unwrap()]);
    assert!(ok);
    assert!(project.join("src/main.rs").exists());

    let manifest = dir.join("backup.ps4manifest");
    let (ok, text) =
        ps4rs(&["manifest", "create", project.to_str().unwrap(), manifest.to_str().unwrap()]);
    assert!(ok && text.contains("entries"));
    let (ok, text) =
        ps4rs(&["manifest", "verify", project.to_str().unwrap(), manifest.to_str().unwrap()]);
    assert!(ok && text.contains("ok:"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pkg_create_list_verify_commands() {
    let dir = std::env::temp_dir().join(format!("ps4rs-pkg-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = dir.join("app");
    std::fs::create_dir_all(app.join("sce_sys")).unwrap();
    std::fs::write(app.join("eboot.bin"), b"\x7fELF homebrew").unwrap();
    std::fs::write(app.join("sce_sys/icon0.png"), b"png").unwrap();
    let out = dir.join("my-homebrew.pkg");
    let (ok, text) = ps4rs(&[
        "pkg",
        "create",
        app.to_str().unwrap(),
        out.to_str().unwrap(),
        "--title-id",
        "CUSA12345",
        "--name",
        "My Homebrew",
    ]);
    assert!(ok, "{text}");
    assert!(text.contains("EP0001-CUSA12345_00-MY_HOMEBREW00000"), "{text}");
    assert!(out.exists());

    // Refuses to overwrite without --force.
    let (ok, _) = ps4rs(&[
        "pkg",
        "create",
        app.to_str().unwrap(),
        out.to_str().unwrap(),
        "--title-id",
        "CUSA12345",
        "--name",
        "My Homebrew",
    ]);
    assert!(!ok);

    let (ok, text) = ps4rs(&["pkg", "list", out.to_str().unwrap()]);
    assert!(ok && text.contains("eboot.bin") && text.contains("sce_sys/param.sfo"), "{text}");
    let (ok, text) = ps4rs(&["pkg", "verify", out.to_str().unwrap()]);
    assert!(ok && text.contains("ok:"), "{text}");
    let (ok, text) = ps4rs(&["inspect-pkg", out.to_str().unwrap()]);
    assert!(ok && text.contains("CUSA12345"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
