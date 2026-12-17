//! `ps4rs` command line interface.
//!
//! Argument parsing is hand-rolled so the whole crate stays free of
//! external dependencies.

use ps4rs::core::checksum::{crc32, fnv1a64_reader};
use ps4rs::core::config::Config;
use ps4rs::core::elf::ElfHeader;
use ps4rs::core::error::{Error, Result};
use ps4rs::core::firmware::Firmware;
use ps4rs::core::pkg::PkgHeader;
use ps4rs::core::save::Manifest;
use ps4rs::core::title::TitleId;
use ps4rs::VERSION;
use std::cmp::Ordering;
use std::fs::File;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "\
ps4rs — Rust toolkit for PS4 homebrew development

USAGE:
    ps4rs <command> [args]

COMMANDS:
    title validate <CUSA12345>        Validate a title ID
    firmware compare <a> <b>          Compare firmware versions
    checksum <file>                   FNV-1a and CRC-32 of a file
    inspect-elf <file>                Show ELF64 header fields
    inspect-pkg <file>                Show PKG header fields
    manifest create <dir> <out>       Checksum a backup directory
    manifest verify <dir> <manifest>  Verify a backup directory
    scaffold <name> <dir>             Create a starter project
    config init <path>                Write a default ps4rs.toml
    probe <host:port>                 Probe a LAN service banner
    --help                            Show this help
    --version                         Show version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn usage_err(what: &str) -> Error {
    Error::InvalidFormat(format!("usage: ps4rs {what}"))
}

#[allow(clippy::too_many_lines)]
fn run(args: &[String]) -> Result<()> {
    let parts: Vec<&str> = args.iter().map(String::as_str).collect();
    match parts.as_slice() {
        [] | ["--help" | "-h" | "help"] => {
            print!("{HELP}");
            Ok(())
        }
        ["--version" | "-V"] => {
            println!("ps4rs {VERSION}");
            Ok(())
        }
        ["title", "validate", raw] => {
            let id = TitleId::parse(raw)?;
            println!(
                "{id} prefix={} number={} retail={}",
                id.prefix(),
                id.number(),
                id.is_retail()
            );
            Ok(())
        }
        ["firmware", "compare", a, b] => {
            let (a, b) = (Firmware::parse(a)?, Firmware::parse(b)?);
            let word = match a.compare(&b) {
                Ordering::Less => "older than",
                Ordering::Equal => "equal to",
                Ordering::Greater => "newer than",
            };
            println!("{a} is {word} {b}");
            Ok(())
        }
        ["checksum", path] => {
            let data = std::fs::read(path)?;
            let fnv = fnv1a64_reader(&data[..])?;
            println!("fnv1a64={fnv:016x} crc32={:08x} size={}", crc32(&data), data.len());
            Ok(())
        }
        ["inspect-elf", path] => {
            let header = ElfHeader::parse(&read_head(path, 4096)?)?;
            println!(
                "elf64 little_endian={} type={} machine={:#x} x86_64={} entry={:#x} program_headers={} section_headers={}",
                header.little_endian,
                header.object_type,
                header.machine,
                header.is_x86_64(),
                header.entry,
                header.program_headers,
                header.section_headers
            );
            Ok(())
        }
        ["inspect-pkg", path] => {
            let header = PkgHeader::parse(&read_head(path, 4096)?)?;
            println!(
                "pkg type={:#x} files={} entries={} body_offset={} body_size={} content_id={} title={}",
                header.pkg_type,
                header.file_count,
                header.entry_count,
                header.body_offset,
                header.body_size,
                header.content_id,
                header
                    .title_id()
                    .map_or_else(|| "-".to_owned(), |id| id.to_string())
            );
            Ok(())
        }
        ["manifest", "create", dir, out] => {
            let manifest = Manifest::create(Path::new(dir))?;
            std::fs::write(out, manifest.to_text())?;
            println!(
                "wrote {} entries, {} bytes total to {out}",
                manifest.entries.len(),
                manifest.total_size()
            );
            Ok(())
        }
        ["manifest", "verify", dir, manifest_path] => {
            let manifest = Manifest::from_text(&std::fs::read_to_string(manifest_path)?)?;
            let problems = manifest.verify(Path::new(dir))?;
            if problems.is_empty() {
                println!("ok: {} entries verified", manifest.entries.len());
                Ok(())
            } else {
                for problem in &problems {
                    println!("{problem}");
                }
                Err(Error::InvalidFormat(format!("{} problem(s) found", problems.len())))
            }
        }
        ["scaffold", name, dir] => {
            let written = ps4rs::core::scaffold::scaffold(name, Path::new(dir))?;
            for path in &written {
                println!("created {}", path.display());
            }
            Ok(())
        }
        ["config", "init", path] => {
            if Path::new(path).exists() {
                return Err(Error::InvalidFormat(format!("{path} already exists")));
            }
            std::fs::write(path, Config::default().to_text())?;
            println!("wrote default config to {path}");
            Ok(())
        }
        ["probe", target] => {
            let result = ps4rs::net::probe(target, ps4rs::net::DEFAULT_TIMEOUT)?;
            println!("connected to {}", result.addr);
            if result.banner.is_empty() {
                println!("banner: (none)");
            } else {
                println!("banner: {}", result.banner);
            }
            Ok(())
        }
        ["title", ..] => Err(usage_err("title validate <CUSA12345>")),
        ["firmware", ..] => Err(usage_err("firmware compare <a> <b>")),
        ["manifest", ..] => Err(usage_err("manifest create|verify <dir> <file>")),
        [other, ..] => Err(Error::InvalidFormat(format!("unknown command {other:?}, try --help"))),
    }
}

/// Read at most `limit` bytes from the start of a file (headers only).
fn read_head(path: &str, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    File::open(path)?.take(limit as u64).read_to_end(&mut buf)?;
    Ok(buf)
}
