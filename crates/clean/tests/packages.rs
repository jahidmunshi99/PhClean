//! The limits between the packages: only this one can change files, and it needs the policy.
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

#[test]
fn the_packages_depend_on_each_other_only_as_designed() {
    let mut found = BTreeMap::new();
    for e in fs::read_dir(crates()).unwrap() {
        let folder = e.unwrap().path();
        let text = fs::read_to_string(folder.join("Cargo.toml")).unwrap();
        // Everything before the dependencies of the tests.
        let shipped = text.split("[dev-dependencies]").next().unwrap();
        let mut uses: Vec<_> = shipped.lines().filter_map(|l| l.strip_prefix("phclean-")).map(|l| l.split(['.', ' ']).next().unwrap().to_owned()).collect();
        uses.sort();
        found.insert(folder.file_name().unwrap().to_string_lossy().into_owned(), uses.join(" "));
    }
    let expected = [("clean", "core platform safety"), ("core", "platform safety"), ("platform", ""), ("safety", "platform"), ("testkit", "platform")];
    assert_eq!(found, expected.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect());
}

/// Clippy refuses the calls in `clippy.toml` everywhere. Only two packages may switch that off: this one, and the tools for tests.
#[test]
fn no_other_package_can_change_files() {
    fn sources(folder: &Path, all: &mut Vec<PathBuf>) {
        for e in fs::read_dir(folder).unwrap() {
            let path = e.unwrap().path();
            if path.is_dir() {
                sources(&path, all);
            } else if path.extension().is_some_and(|e| e == "rs") {
                all.push(path);
            }
        }
    }
    let system_calls = [
        "renameat",
        "unlinkat",
        "SetFileInformationByHandle",
        "NtSetInformationFile",
        "RecycleItem",
        "trashItem",
        "DeleteFile",
        "MoveFile",
        "IFileOperation",
        "SHFileOperation",
        "removeItem",
        "Command::new",
    ];
    for name in ["crates/core", "crates/platform", "crates/safety", "app/service", "app/src-tauri"] {
        let mut all = Vec::new();
        sources(&crates().parent().unwrap().join(name).join("src"), &mut all);
        assert!(!all.is_empty());
        for path in all {
            let text = fs::read_to_string(&path).unwrap();
            let shipped = text.split("#[cfg(test)]").next().unwrap();
            // It starts the file manager of the system to show a folder, and nothing else.
            let shows_folders = path.ends_with("app/src-tauri/src/desktop.rs");
            assert!(shows_folders || !shipped.contains("disallowed_methods"), "{}", path.display());
            for call in system_calls.iter().filter(|c| !shows_folders || **c != "Command::new") {
                assert!(!shipped.contains(call), "{call} in {}", path.display());
            }
        }
    }
}
