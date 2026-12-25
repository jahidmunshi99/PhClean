//! A small copy of a file's content for the screen. The interface never gets a path or an open file.

use phclean_platform::{Folder, Problem};
use std::io::Read;
use std::path::Path;

const TEXT: usize = 64 * 1024;
const PICTURE: u64 = 20 * 1000 * 1000;

#[derive(Debug, PartialEq, Eq)]
pub enum Preview {
    Text {
        text: String,
        /// There is more in the file.
        cut: bool,
    },
    Picture {
        kind: &'static str,
        bytes: Vec<u8>,
    },
    /// Only name, type, size and dates are shown.
    Facts,
}

pub fn preview(path: &Path) -> Result<Preview, Problem> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Problem::InvalidName) };
    let (mut file, meta) = Folder::open(parent)?.open_file(name)?;
    let size = meta.snapshot.size;
    let mut bytes = Vec::new();
    file.by_ref().take(TEXT as u64).read_to_end(&mut bytes)?;
    if let Some(kind) = picture(&bytes) {
        if size > PICTURE {
            return Ok(Preview::Facts);
        }
        file.take(PICTURE - TEXT as u64).read_to_end(&mut bytes)?;
        return Ok(Preview::Picture { kind, bytes });
    }
    if !is_text_name(&name.to_string_lossy()) {
        return Ok(Preview::Facts);
    }
    let end = match std::str::from_utf8(&bytes) {
        Ok(_) => bytes.len(),
        // Only the last letter may be cut in half.
        Err(e) if bytes.len() == TEXT && e.valid_up_to() + 4 > TEXT => e.valid_up_to(),
        Err(_) => return Ok(Preview::Facts),
    };
    bytes.truncate(end);
    match String::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => Ok(Preview::Text { cut: size > text.len() as u64, text }),
        _ => Ok(Preview::Facts),
    }
}

/// By content, not by name.
fn picture(start: &[u8]) -> Option<&'static str> {
    match start {
        [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, ..] => Some("image/png"),
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

fn is_text_name(name: &str) -> bool {
    let ending = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    ["txt", "md", "log", "csv", "tsv", "json", "toml", "yaml", "yml", "ini", "cfg", "conf", "rs", "py", "js", "ts", "c", "h", "cpp", "java", "go", "sh", "sql"]
        .contains(&ending.as_str())
}
