//! A small copy of a file's content for the screen. The interface never gets a path or an open file.

use phclean_platform::{Folder, Problem};
use std::io::Read;
use std::path::Path;

const TEXT: usize = 64 * 1024;
const PICTURE: u64 = 20 * 1000 * 1000;
/// A small file can hold a picture that needs gigabytes of memory on the screen.
const PIXELS: u64 = 100 * 1000 * 1000;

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
        return Ok(match pixels(kind, &bytes) {
            Some(1..=PIXELS) => Preview::Picture { kind, bytes },
            _ => Preview::Facts,
        });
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

/// Width times height, as the start of the picture says. `None` if it does not say.
fn pixels(kind: &str, bytes: &[u8]) -> Option<u64> {
    let at = |place: usize, count: usize| bytes.get(place..place + count);
    let big = |place, count| Some(at(place, count)?.iter().fold(0, |n, b| n << 8 | u64::from(*b)));
    let little = |place, count| Some(at(place, count)?.iter().rev().fold(0, |n, b| n << 8 | u64::from(*b)));
    match kind {
        "image/png" => Some(big(16, 4)? * big(20, 4)?),
        "image/gif" => Some(little(6, 2)? * little(8, 2)?),
        "image/webp" => match at(12, 4)? {
            b"VP8X" => Some((little(24, 3)? + 1) * (little(27, 3)? + 1)),
            b"VP8L" => little(21, 4).map(|n| ((n & 0x3fff) + 1) * ((n >> 14 & 0x3fff) + 1)),
            b"VP8 " => Some((little(26, 2)? & 0x3fff) * (little(28, 2)? & 0x3fff)),
            _ => None,
        },
        // A JPEG is a row of parts with their lengths. One of the first ones has the measures.
        _ => {
            let mut place = 2;
            loop {
                match at(place, 2)? {
                    [0xff, 0xff] => place += 1,
                    [0xff, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf] => return Some(big(place + 5, 2)? * big(place + 7, 2)?),
                    [0xff, 0x01 | 0xd0..=0xd7] => place += 2,
                    [0xff, _] => place += 2 + big(place + 2, 2)? as usize,
                    _ => return None,
                }
            }
        }
    }
}

fn is_text_name(name: &str) -> bool {
    let ending = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    ["txt", "md", "log", "csv", "tsv", "json", "toml", "yaml", "yml", "ini", "cfg", "conf", "rs", "py", "js", "ts", "c", "h", "cpp", "java", "go", "sh", "sql"]
        .contains(&ending.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_of_pictures() {
        // 300 x 517 points, so that both bytes of each number count.
        let jpeg = |parts: &[u8]| [b"\xff\xd8".as_slice(), parts, b"\xff\xc2\0\x11\x08\x02\x05\x01\x2c"].concat();
        let cases: &[(&str, Vec<u8>)] = &[
            ("image/png", b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\x01\x2c\0\0\x02\x05".to_vec()),
            ("image/gif", b"GIF89a\x2c\x01\x05\x02".to_vec()),
            ("image/webp", b"RIFF....WEBPVP8X........\x2b\x01\0\x04\x02\0".to_vec()),
            ("image/webp", b"RIFF....WEBPVP8L....\x2f\x2b\x01\x81\xf0".to_vec()),
            ("image/webp", b"RIFF....WEBPVP8 .......\x9d\x01\x2a\x2c\xc1\x05\x82".to_vec()),
            ("image/jpeg", jpeg(b"\xff\xe1\x01\x02".iter().chain(&[0xff; 256]).copied().collect::<Vec<_>>().as_slice())),
            ("image/jpeg", jpeg(b"\xff\xd0\xff\x01\xff\xff\xfe\0\x03x")),
        ];
        for (i, (kind, bytes)) in cases.iter().enumerate() {
            assert_eq!(pixels(kind, bytes), Some(300 * 517), "{i}");
            for end in 0..bytes.len().min(24) {
                assert_eq!(pixels(kind, &bytes[..end]), None, "{i}, cut after {end}");
            }
        }
    }
}
