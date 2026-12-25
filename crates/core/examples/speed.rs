//! Time and memory of a scan, of the duplicate search and of the storage analysis over made-up files.
//!
//! `cargo run --release -p phclean-core --example speed -- 1000000`
//! The program fails if a target of docs/PERFORMANCE_BENCHMARKS.md is missed.
#![allow(clippy::disallowed_methods)]

use phclean_core::analysis::Analysis;
use phclean_core::duplicates::{self, Options};
use phclean_core::scan::{Control, Exclusions, Scan, scan};
use phclean_platform::Kind;
use phclean_safety::Policy;
use phclean_testkit::World;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

type Any = Box<dyn std::error::Error>;

fn main() -> Result<ExitCode, Any> {
    let files: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(100_000);
    let mut good = true;
    let mut report = |ok: bool, what: &str, seen: String| {
        println!("| {} | {what} | {seen} |", if ok { "PASS" } else { "**FAIL**" });
        good &= ok;
    };
    let world = World::new();
    let root = world.home("tree");
    fs::create_dir(&root)?;
    let started = Instant::now();
    let (made, folders, bytes) = build(&root, files)?;
    println!("| Result | Check | Observed |\n|---|---|---|");
    println!("| | Made-up files | {made} in {folders} folders, made in {:.0} s |", started.elapsed().as_secs_f32());
    let run = || -> (f64, Scan) {
        watch("start");
        let started = Instant::now();
        let s = scan(std::slice::from_ref(&root), &Exclusions::default(), &Control::default());
        let t = started.elapsed().as_secs_f64();
        println!("scan {t:.1} s");
        watch("stop");
        (t, s)
    };
    let limit = 60.0 * files as f64 / 1e6;
    // Files that were just made are still in the cache. A command that empties it exists only on Linux and macOS.
    let (first, _) = run();
    report(first < limit, "First scan", format!("{first:.1} s"));
    if clear_cache() {
        let mut cold: Vec<f64> = (0..3).map(|_| if clear_cache() { run().0 } else { f64::MAX }).collect();
        report(middle(&mut cold) < limit, "Scan with an empty cache", format!("{cold:.1?} s"));
    }
    if cfg!(windows) && clear_cache() {
        watch("start");
        let started = Instant::now();
        let _ = Command::new("robocopy").arg(&root).args(["C:\\nothing", "/L", "/E", "/NFL", "/NDL", "/NJH", "/MT:8", "/BYTES"]).status();
        println!("control robocopy {:.1} s", started.elapsed().as_secs_f64());
        watch("stop");
    }
    let mut warm: Vec<f64> = (0..3).map(|_| run().0).collect();
    report(middle(&mut warm) < limit, "Scan with a warm cache", format!("{warm:.1?} s"));
    let (_, s) = run();
    let t = &s.tree;
    let count = |k| t.ids().filter(|&i| t.kind(i) == k).count() as u64;
    let sum: u64 = t.ids().filter(|&i| t.kind(i) == Kind::File).map(|i| t.size(i)).sum();
    let seen = (count(Kind::File), count(Kind::Folder) - 1, sum);
    report(
        seen == (made, folders, bytes) && t.unreadable().is_empty(),
        "Everything is counted",
        format!("{} files, {} folders, {} bytes", seen.0, seen.1, seen.2),
    );
    let started = Instant::now();
    let all = Analysis::new(t);
    println!("| | Sizes of all folders | {:.0} ms, {} largest files |", started.elapsed().as_secs_f64() * 1e3, all.largest_files(1, 100).len());
    let highest = memory() as f64 / 1e6;
    report(highest < 500.0, "Highest memory of the program", format!("{highest:.0} MB, the tree itself {:.0} MB", t.memory() as f64 / 1e6));

    let control = Control::default();
    let took = std::thread::scope(|scope| {
        let job = scope.spawn(|| scan(std::slice::from_ref(&root), &Exclusions::default(), &control));
        std::thread::sleep(std::time::Duration::from_secs_f64(middle(&mut warm) / 3.0));
        let started = Instant::now();
        control.cancel();
        job.join().map(|s| (s.cancelled, started.elapsed()))
    });
    let (cancelled, took) = took.map_err(|_| "the scan failed")?;
    report(cancelled && took.as_secs_f64() < 1.0, "Time to cancel", format!("{:.0} ms", took.as_secs_f64() * 1e3));

    // Two equal files of 1 GB must not fill the memory.
    let before = memory();
    for n in ["one", "two"] {
        let mut f = File::create_new(world.home("Pictures").join(n))?;
        let part: Vec<u8> = (0..1 << 20).map(|i: u32| (i.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
        for _ in 0..1000 {
            f.write_all(&part)?;
        }
    }
    let two = scan(&[world.home("Pictures")], &Exclusions::default(), &Control::default());
    let options = Options { min_size: 1, readers: 2, always_keep: vec![], passing: vec![] };
    let started = Instant::now();
    let found = duplicates::find(&two.tree, &Policy::new(&world.places, false), &options, &Control::default());
    let seconds = started.elapsed().as_secs_f64();
    let more = memory().saturating_sub(before) as f64 / 1e6;
    report(found.groups.len() == 1 && more < 100.0, "Two equal files of 1 GB", format!("{:.0} MB/s, {more:.0} MB more memory", 2.0 * 1048.6 / seconds));
    Ok(if good { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn watch(step: &str) {
    if cfg!(windows) {
        let _ = Command::new("pwsh").args(["-NoProfile", "-File", "tools/test/watch.ps1", step]).status();
    }
}

fn middle(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

/// Always the same tree: 80 percent small folders, 10 percent in one wide folder, 10 percent in a deep one.
fn build(root: &Path, files: u64) -> Result<(u64, u64, u64), Any> {
    let (wide, deep) = (files / 10, files / 10);
    let small = files - wide - deep;
    let threads = 8;
    let size = |i: u64| i.wrapping_mul(2_654_435_761) % 16_385;
    let make = |path: &Path, i: u64| -> std::io::Result<u64> {
        // A length without content: the scan reads only details, and the disk stays free.
        File::create_new(path)?.set_len(size(i))?;
        Ok(size(i))
    };
    let mut deep_path = root.join("deep");
    fs::create_dir(&deep_path)?;
    let mut folders = 2; // "deep" and "wide"
    let mut bytes = 0;
    for level in 0..200 {
        for i in 0..deep / 200 {
            bytes += make(&deep_path.join(format!("d{level}-{i}")), i)?;
        }
        deep_path.push("n");
        // The full path stays below the limits of simple file calls, except on Windows, where Rust handles it.
        fs::create_dir(&deep_path)?;
        folders += 1;
    }
    let made_deep = deep / 200 * 200;
    fs::create_dir(root.join("wide"))?;
    let parts: Vec<_> = std::thread::scope(|scope| {
        (0..threads)
            .map(|t| {
                let (make, root) = (&make, root);
                scope.spawn(move || -> std::io::Result<(u64, u64)> {
                    let (mut folders, mut bytes) = (0, 0);
                    let mut i = t;
                    while i < wide {
                        bytes += make(&root.join(format!("wide/w{i}.tmp")), i)?;
                        i += threads;
                    }
                    let top = root.join(format!("t{t}"));
                    fs::create_dir(&top)?;
                    folders += 1;
                    let share = small / threads + u64::from(t < small % threads);
                    for i in 0..share {
                        let folder = top.join(format!("{}", i / 1000)).join(format!("folder {}", i / 10 % 100));
                        if i % 1000 == 0 {
                            fs::create_dir(folder.parent().unwrap())?;
                            folders += 1;
                        }
                        if i % 10 == 0 {
                            fs::create_dir(&folder)?;
                            folders += 1;
                        }
                        bytes += make(&folder.join(format!("made up file {i}.dat")), i)?;
                    }
                    Ok((folders, bytes))
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect()
    });
    for part in parts {
        let (f, b) = part?;
        folders += f;
        bytes += b;
    }
    Ok((small + wide + made_deep, folders, bytes))
}

/// Empties the file cache of the system. Needs a throwaway computer where `sudo` asks nothing.
fn clear_cache() -> bool {
    let command: &[&str] = if cfg!(target_os = "linux") {
        &["sudo", "-n", "sysctl", "-q", "vm.drop_caches=3"]
    } else if cfg!(target_os = "macos") {
        &["sudo", "-n", "purge"]
    } else {
        let Ok(disk) = std::env::var("PHCLEAN_SPEED_DISK") else { return false };
        // Taking a disk away and giving it back empties everything the system remembers about it.
        let again = format!("Dismount-DiskImage '{disk}' | Out-Null; Mount-DiskImage '{disk}' | Out-Null; while (!(Test-Path V:\\)) {{ Start-Sleep -m 200 }}");
        return Command::new("pwsh").args(["-NoProfile", "-c", &again]).status().is_ok_and(|s| s.success());
    };
    let _ = Command::new("sync").status();
    Command::new(command[0]).args(&command[1..]).output().is_ok_and(|o| o.status.success())
}

/// The most memory this program has used, in bytes.
#[cfg(target_os = "linux")]
fn memory() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:")).unwrap_or("0");
    line.split_whitespace().next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0) * 1024
}

#[cfg(target_os = "macos")]
fn memory() -> u64 {
    use std::ffi::{c_int, c_long};
    #[repr(C)]
    struct Usage {
        times: [c_long; 4],
        max_rss: c_long,
        rest: [c_long; 13],
    }
    unsafe extern "C" {
        fn getrusage(who: c_int, usage: *mut Usage) -> c_int;
    }
    let mut usage = Usage { times: [0; 4], max_rss: 0, rest: [0; 13] };
    // SAFETY: the structure has the layout of the system and lives through the call.
    unsafe { getrusage(0, &mut usage) };
    let _ = (usage.times, usage.rest);
    usage.max_rss as u64
}

#[cfg(windows)]
fn memory() -> u64 {
    use windows::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: the structure lives through the call and has the size that is given.
    let _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size) };
    m.PeakWorkingSetSize as u64
}
