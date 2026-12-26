//! The numbers of a drive are those that the system itself shows (STO-01).
#![allow(clippy::disallowed_methods)]

use phclean_platform::volume_of;
use std::process::Command;

/// Total and free bytes of the volume that holds the temporary folder, from a tool of the system.
fn from_the_system(place: &std::path::Path) -> (u64, u64) {
    let run = |program: &str, args: &[&str]| {
        let out = Command::new(program).args(args).output().unwrap();
        assert!(out.status.success(), "{program}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    };
    let place = place.to_str().unwrap();
    if cfg!(windows) {
        let ask = format!("$d = [IO.DriveInfo]::new('{place}'); \"$($d.TotalSize) $($d.AvailableFreeSpace)\"");
        let answer = run("powershell", &["-NoProfile", "-Command", &ask]);
        let mut numbers = answer.split_whitespace().map(|n| n.parse().unwrap());
        (numbers.next().unwrap(), numbers.next().unwrap())
    } else {
        let answer = run("df", &["-Pk", place]);
        let numbers: Vec<u64> = answer.lines().nth(1).unwrap().split_whitespace().skip(1).take(3).map(|n| n.parse().unwrap()).collect();
        (numbers[0] * 1024, numbers[2] * 1024)
    }
}

#[test]
fn a_drive_has_the_numbers_of_the_system() {
    let folder = std::env::temp_dir().canonicalize().unwrap();
    let folder = std::path::PathBuf::from(folder.to_str().unwrap().trim_start_matches(r"\\?\"));
    let ours = volume_of(&folder).expect("the system lists the drive of the temporary folder");
    let (total, free) = from_the_system(&ours.place);
    println!("{}: total {} and {total}, free {} and {free}", ours.place.display(), ours.total, ours.available);
    assert!(ours.total.abs_diff(total) <= total / 100, "total: {} here, {total} from the system", ours.total);
    // Other programs write in the meantime. On a Mac, the system can also count space that it would free when needed.
    if !cfg!(target_os = "macos") {
        assert!(ours.available.abs_diff(free) <= total / 100, "free: {} here, {free} from the system", ours.available);
    }
}
