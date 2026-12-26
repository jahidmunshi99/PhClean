use std::time::{SystemTime, UNIX_EPOCH};

pub fn seconds() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub second: i64,
}

/// The local date and time. Falls back to UTC if the system does not say.
pub fn local(seconds: i64) -> Date {
    utc(seconds + offset(seconds))
}

/// Wrong by an hour for a few hours in the year when the clock changes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn from_local(local: i64) -> i64 {
    local - offset(local)
}

pub fn utc(s: i64) -> Date {
    // Days to a date: https://howardhinnant.github.io/date_algorithms.html#civil_from_days
    let (days, rest) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    Date { year: yoe + era * 400 + i64::from(month <= 2), month, day, hour: rest / 3600, minute: rest / 60 % 60, second: rest % 60 }
}

/// Seconds between local time and UTC.
#[cfg(unix)]
fn offset(seconds: i64) -> i64 {
    use std::ffi::{c_char, c_int, c_long};
    /// The layout of `struct tm` is the same in glibc, musl and macOS.
    #[repr(C)]
    struct Tm {
        fields: [c_int; 9],
        gmtoff: c_long,
        zone: *const c_char,
    }
    unsafe extern "C" {
        fn localtime_r(time: *const i64, result: *mut Tm) -> *mut Tm;
    }
    let mut tm = Tm { fields: [0; 9], gmtoff: 0, zone: std::ptr::null() };
    // SAFETY: both pointers are valid for the call. All supported systems are 64-bit, so time_t is i64.
    if unsafe { localtime_r(&seconds, &mut tm) }.is_null() { 0 } else { tm.gmtoff as i64 }
}

#[cfg(windows)]
fn offset(seconds: i64) -> i64 {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};
    let ticks = ((seconds + 11_644_473_600) * 10_000_000) as u64;
    let time = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut local, mut result) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
    // SAFETY: all structures live through the calls.
    let done = unsafe {
        FileTimeToSystemTime(&time, &mut utc)
            .and_then(|()| SystemTimeToTzSpecificLocalTime(None, &utc, &mut local))
            .and_then(|()| SystemTimeToFileTime(&local, &mut result))
    };
    match done {
        Ok(()) => (((result.dwHighDateTime as u64) << 32 | result.dwLowDateTime as u64) as i64 - ticks as i64) / 10_000_000,
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        let text = |s| {
            let d = utc(s);
            format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute, d.second)
        };
        assert_eq!(text(0), "1970-01-01 00:00:00");
        assert_eq!(text(951_782_399), "2000-02-28 23:59:59");
        assert_eq!(text(951_782_400), "2000-02-29 00:00:00");
        assert_eq!(text(1_798_199_999), "2026-12-25 11:59:59");
        assert!(offset(1_798_199_999).abs() <= 14 * 3600);
    }

    /// The test starts itself again with another time zone, because a program must not change its own while it runs.
    #[cfg(unix)]
    #[test]
    fn time_zones() {
        if std::env::var("TZ").as_deref() == Ok("PHC-6") {
            let d = local(0);
            assert_eq!((d.day, d.hour, from_local(6 * 3600)), (1, 6, 0));
            println!("six hours ahead");
            return;
        }
        let mut again = std::process::Command::new(std::env::current_exe().unwrap());
        let out = again.args(["--exact", "time::tests::time_zones", "--nocapture"]).env("TZ", "PHC-6").output().unwrap();
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("six hours ahead"), "{out:?}");
    }
}
