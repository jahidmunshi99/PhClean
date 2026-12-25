use std::ffi::OsStr;

/// Files with these names hold personal data of a browser or mail program. No cleaning rule may touch them, wherever they are.
pub const SENSITIVE: [&str; 11] =
    ["Cookies", "Login Data", "History", "Bookmarks", "Web Data", "Preferences", "Sessions", "places.sqlite", "logins.json", "key4.db", "cookies.sqlite"];

pub fn is_sensitive(name: &OsStr) -> bool {
    // Databases have companions such as "Cookies-journal" and "places.sqlite-wal".
    let name = name.to_string_lossy().to_lowercase();
    let main = ["-journal", "-wal", "-shm"].iter().find_map(|end| name.strip_suffix(end)).unwrap_or(&name);
    SENSITIVE.iter().any(|s| s.to_lowercase() == main)
}

/// Names that the system does not address clearly. On Windows, some calls silently read them as something else.
pub fn is_unclear(name: &OsStr) -> bool {
    if cfg!(windows) { is_unclear_on_windows(name) } else { name.as_encoded_bytes().contains(&0) }
}

fn is_unclear_on_windows(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else { return true };
    let stem = name.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let numbered =
        |s: &str| (s.starts_with("COM") || s.starts_with("LPT")) && s.chars().count() == 4 && s.ends_with(|c: char| c.is_ascii_digit() || "¹²³".contains(c));
    name.is_empty()
        || name.ends_with(['.', ' '])
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
        || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
        || numbered(&stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_names_and_their_companions() {
        for n in ["Cookies", "cookies", "Cookies-journal", "places.sqlite-wal", "KEY4.DB", "Login Data", "history-shm"] {
            assert!(is_sensitive(OsStr::new(n)), "{n}");
        }
        for n in ["f_000001", "index", "data_0", "Cookies2", "My History.txt", "-journal"] {
            assert!(!is_sensitive(OsStr::new(n)), "{n}");
        }
    }

    #[test]
    fn unclear_names_on_windows() {
        for n in ["a.", "a ", "NUL", "nul.txt", "Com1", "COM¹.log", "lpt9", "a:b", "a\u{1}", "", "con .txt", "a?", "CONIN$"] {
            assert!(is_unclear_on_windows(OsStr::new(n)), "{n:?}");
        }
        for n in ["a", ".a", "a.b", "null", "COM", "COM10", "COMA", "ü 漢字.txt", "console.log", "XCOM1"] {
            assert!(!is_unclear_on_windows(OsStr::new(n)), "{n:?}");
        }
    }

    #[test]
    fn unclear_names_here() {
        assert!(is_unclear(OsStr::new("a\0b")));
        assert!(!is_unclear(OsStr::new("a b")));
        assert_eq!(is_unclear(OsStr::new("a:b")), cfg!(windows));
    }
}
