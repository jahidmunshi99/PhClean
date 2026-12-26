//! A file can have any name. Reports, the screen and the patterns of the rules have to read all of them right.
#![no_main]

use libfuzzer_sys::fuzz_target;
use phclean_core::export::{Table, path_cell};
use phclean_core::matches;
use phclean_core::tree::{display, display_path};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The plain way to compare with a pattern, slow but easy to believe.
fn slow(pattern: &[char], name: &[char]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some(('*', rest)) => (0..=name.len()).any(|n| slow(rest, &name[n..])),
        Some((c, rest)) => name.first() == Some(c) && slow(rest, &name[1..]),
    }
}

/// Reads one line of CSV the way a spreadsheet does.
fn cells(line: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    let (mut quoted, mut letters) = (false, line.chars().peekable());
    while let Some(c) = letters.next() {
        match c {
            '"' if quoted && letters.peek() == Some(&'"') => all.last_mut().unwrap().push(letters.next().unwrap()),
            '"' => quoted = !quoted,
            ',' if !quoted => all.push(String::new()),
            c => all.last_mut().unwrap().push(c),
        }
    }
    assert!(!quoted, "a quote stays open");
    all
}

fuzz_target!(|bytes: &[u8]| {
    let cut = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    let (name, pattern) = (OsStr::from_bytes(&bytes[..cut]), String::from_utf8_lossy(&bytes[cut..]));
    let shown = display(name);
    assert!(!shown.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')), "{shown:?} hides something");

    let path = Path::new("/home/me").join(Path::new(name).strip_prefix("/").unwrap_or(Path::new(name)));
    let table = Table { columns: vec!["path", "size"], rows: vec![vec![path_cell(&path, None), 7.into()], vec![shown.as_str().into(), 8.into()]] };
    let json: serde_json::Value = serde_json::from_str(&table.to_json()).expect("valid JSON");
    assert_eq!(json[0]["path"], display_path(&path));
    assert_eq!((&json[1]["path"], &json[1]["size"]), (&shown.as_str().into(), &8.into()));
    let csv = table.to_csv();
    let line = csv.strip_prefix("\"path\",\"size\"\r\n").unwrap().split("\r\n").nth(1).unwrap();
    let read = cells(line);
    assert_eq!((read.len(), read[1].as_str()), (2, "8"));
    assert!(!read[0].starts_with(['=', '+', '-', '@', '\t', '\r']), "{read:?} is a formula");
    assert!(read[0] == shown || read[0].strip_prefix('\'') == Some(&shown));

    let (short, pattern): (String, String) = (shown.chars().take(12).collect(), pattern.chars().take(8).collect());
    let letters = |s: &str| s.chars().collect::<Vec<_>>();
    assert_eq!(matches(&pattern, &short, false), slow(&letters(&pattern), &letters(&short)), "{pattern:?} {short:?}");
});
