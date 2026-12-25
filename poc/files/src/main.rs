//! Test programs of Phase 4. They work only on made-up files in a marked folder.
//! See poc/README.md.

mod area;
mod checks;
mod folder;
mod report;
mod trash;
mod tree;

use std::path::{Path, PathBuf};

const HELP: &str = "phclean-poc-files <moves|race|trash|speed|cloud|browsers|crash> [--at FOLDER] [--other FOLDER] [--n NUMBER] [--title TEXT] [--expect WORD] [--real-trash yes]";

struct Options {
    at: Option<PathBuf>,
    other: Option<PathBuf>,
    n: Option<u64>,
    title: String,
    expect: String,
    real_trash: bool,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let check = args.next().unwrap_or_default();
    let mut o = Options { at: None, other: None, n: None, title: std::env::consts::OS.into(), expect: String::new(), real_trash: false };
    while let Some(flag) = args.next() {
        let value = args.next().unwrap_or_default();
        match flag.as_str() {
            "--at" => o.at = Some(value.into()),
            "--other" => o.other = Some(value.into()),
            "--n" => o.n = value.parse().ok(),
            "--title" => o.title = value,
            "--expect" => o.expect = value,
            "--real-trash" => o.real_trash = value == "yes",
            _ => return eprintln!("{HELP}"),
        }
    }
    let at: Option<&Path> = o.at.as_deref();
    let done = match check.as_str() {
        "moves" => checks::moves::run(at, o.other.as_deref(), &o.title),
        "race" => checks::race::run(at, o.n.unwrap_or(100_000), &o.title),
        "trash" => checks::bin::run(at, o.real_trash, &o.expect, &o.title),
        "cloud" => checks::cloud::run(at, &o.title),
        "browsers" => checks::browsers::run(&o.expect, &o.title),
        "speed" => checks::speed::run(at, o.n.unwrap_or(1_000_000), &o.title),
        "crash" => checks::crash::run(at, &o.title),
        "crash-setup" => checks::crash::setup_main(at.unwrap_or(Path::new(""))),
        "crash-verify" => checks::crash::verify_main(at.unwrap_or(Path::new(""))),
        // Used only by "crash", which starts this program again to kill it.
        "crash-child" => checks::crash::child_main(at.unwrap_or(Path::new("")), &o.title, o.n.unwrap_or(0) as u32),
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    };
    match done {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            println!("**The test program stopped:** {e}\n");
            std::process::exit(3);
        }
    }
}
