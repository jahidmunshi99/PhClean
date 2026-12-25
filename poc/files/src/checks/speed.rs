//! P4-07: time, memory and cancel time of a scan over made-up files.

use crate::area::Area;
use crate::folder::Kind;
use crate::report::Report;
use crate::tree::scan;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

type Any = Box<dyn std::error::Error>;

pub fn run(at: Option<&Path>, files: u64, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-07 Scan of {files} files, {title}"));
    let area = Area::new(at)?;
    let root = area.dir("tree")?;
    let started = Instant::now();
    let (made, folders, bytes) = build(&root, files)?;
    report.note(
        "Made-up files",
        format!(
            "{made} files in {folders} folders, up to 16 KB each, 200 levels deep in one place, {} in the widest folder, made in {:.0} s",
            made / 10,
            started.elapsed().as_secs_f32()
        ),
    );
    let processors = std::thread::available_parallelism()?.get();
    let workers = processors.min(8);
    let base = memory();

    let mut warm = Vec::new();
    let mut cold = Vec::new();
    let runs = 5;
    let can_clear = clear_cache();
    if can_clear {
        for _ in 0..runs {
            clear_cache();
            cold.push(scan(&root, workers, None)?.time.as_secs_f64());
            eprintln!("empty cache: {:.2} s", cold[cold.len() - 1]);
        }
    }
    let mut last = None;
    for _ in 0..runs {
        drop(last.take());
        let s = scan(&root, workers, None)?;
        warm.push(s.time.as_secs_f64());
        eprintln!("warm cache: {:.2} s", warm[warm.len() - 1]);
        last = Some(s);
    }
    let s = last.unwrap();
    let after = memory();
    let counted = (s.tree.count(Kind::File) as u64, s.tree.count(Kind::Folder) as u64 - 1, s.tree.bytes());
    report.check(
        counted == (made, folders, bytes) && s.tree.unreadable == 0,
        "Every file, folder and byte is counted",
        format!("{} files, {} folders, {} bytes, {} unreadable", counted.0, counted.1, counted.2, s.tree.unreadable),
    );
    let limit = 60.0 * files as f64 / 1e6;
    if can_clear {
        report.check(middle(&mut cold) < limit, format!("Time with an empty cache, {workers} workers on {processors} processors"), spread(&mut cold));
    } else {
        report.not_run("Time with an empty cache", "this system offers no command to empty it");
    }
    report.check(middle(&mut warm) < limit, format!("Time with a warm cache, {workers} workers"), spread(&mut warm));
    let one = scan(&root, 1, None)?.time.as_secs_f64();
    report.note("Time with a warm cache, 1 worker", format!("{one:.2} s"));
    let mb = |b: u64| b as f64 / 1e6;
    report.check(
        mb(after) < 500.0,
        "Highest memory of the whole program",
        format!("{:.0} MB, {:.0} MB before the scans. The tree itself: {:.0} MB", mb(after), mb(base), mb(s.tree.memory() as u64)),
    );
    let started = Instant::now();
    let sums = s.tree.folder_sizes();
    report.note(
        "Sizes of all folders",
        format!("{:.0} ms, {} nodes, newest item {:?}", started.elapsed().as_secs_f64() * 1e3, sums.len(), s.tree.newest_name().is_some()),
    );
    report.note("Longest folder queue", s.longest_queue.to_string());
    let stop = scan(&root, workers, Some(Duration::from_secs_f64(middle(&mut warm) / 3.0)))?;
    let took = stop.cancelled_after.unwrap();
    report.check(
        took < Duration::from_secs(1),
        "Time to cancel",
        format!("{:.1} ms, after {} of {} files", took.as_secs_f64() * 1e3, stop.tree.count(Kind::File), made),
    );
    Ok(report.finish())
}

fn middle(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn spread(times: &mut [f64]) -> String {
    let m = middle(times);
    format!("{m:.2} s, from {:.2} to {:.2} in {} runs", times[0], times[times.len() - 1], times.len())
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
        return false;
    };
    #[cfg(unix)]
    rustix::fs::sync();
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
    unsafe { getrusage(0, &mut usage) };
    let _ = (usage.times, usage.rest);
    usage.max_rss as u64
}

#[cfg(windows)]
fn memory() -> u64 {
    use windows::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size) };
    m.PeakWorkingSetSize as u64
}
