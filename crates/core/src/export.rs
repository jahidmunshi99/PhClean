//! Reports as CSV or JSON. The caller writes them where the user chose.

use crate::tree::display_path;
use std::fmt::Write;
use std::path::Path;

pub enum Cell {
    Text(String),
    Number(u64),
}

impl From<&str> for Cell {
    fn from(s: &str) -> Cell {
        Cell::Text(s.into())
    }
}
impl From<u64> for Cell {
    fn from(n: u64) -> Cell {
        Cell::Number(n)
    }
}

pub struct Table {
    pub columns: Vec<&'static str>,
    pub rows: Vec<Vec<Cell>>,
}

/// A path for a report. With `hide`, the home folder and so the name of the user is replaced by `~`.
pub fn path_cell(path: &Path, hide: Option<&Path>) -> Cell {
    let short = hide.and_then(|home| path.strip_prefix(home).ok()).map(|rest| Path::new("~").join(rest));
    Cell::Text(display_path(short.as_deref().unwrap_or(path)))
}

impl Table {
    pub fn to_csv(&self) -> String {
        let mut out = String::new();
        let line = |cells: Vec<String>, out: &mut String| {
            out.push_str(&cells.join(","));
            out.push_str("\r\n");
        };
        line(self.columns.iter().map(|c| csv(c)).collect(), &mut out);
        for row in &self.rows {
            let cells = row.iter().map(|c| match c {
                Cell::Text(t) => csv(t),
                Cell::Number(n) => n.to_string(),
            });
            line(cells.collect(), &mut out);
        }
        out
    }

    pub fn to_json(&self) -> String {
        let mut out = String::from("[");
        for (i, row) in self.rows.iter().enumerate() {
            out.push_str(if i == 0 { "\n  {" } else { ",\n  {" });
            for (n, (column, cell)) in self.columns.iter().zip(row).enumerate() {
                let value = match cell {
                    Cell::Text(t) => json(t),
                    Cell::Number(n) => n.to_string(),
                };
                let _ = write!(out, "{}{}: {value}", if n == 0 { "" } else { ", " }, json(column));
            }
            out.push('}');
        }
        out.push_str("\n]\n");
        out
    }
}

/// Text that starts like a formula gets a quote sign in front, so that a spreadsheet does not run a file name.
fn csv(text: &str) -> String {
    let safe = if text.starts_with(['=', '+', '-', '@', '\t', '\r', '\n']) { format!("'{text}") } else { text.to_owned() };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_only_text() {
        let home = Path::new(if cfg!(windows) { r"C:\Users\me" } else { "/home/me" });
        let table = Table {
            columns: vec!["path", "size"],
            rows: vec![vec![path_cell(&home.join("a\"b"), Some(home)), 5.into()], vec!["=HYPERLINK(\"x\")".into(), 0.into()], vec!["-1+1\\".into(), 1.into()]],
        };
        let slash = std::path::MAIN_SEPARATOR;
        let rows = format!("\"path\",\"size\"\r\n\"~{slash}a\"\"b\",5\r\n\"'=HYPERLINK(\"\"x\"\")\",0\r\n\"'-1+1\\\",1\r\n");
        assert_eq!(table.to_csv(), rows);
        let json = table.to_json();
        assert!(json.contains("{\"path\": \"=HYPERLINK(\\\"x\\\")\", \"size\": 0}"), "{json}");
        assert!(json.contains("\"-1+1\\\\\""), "{json}");
        assert!(!table.to_csv().contains("me"));
        assert_eq!(super::json("a\n\u{1f} b"), "\"a\\u000a\\u001f b\"");
        assert!(matches!(path_cell(home, None), Cell::Text(t) if t.ends_with("me")));
    }
}
