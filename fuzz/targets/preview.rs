//! A preview reads files that anybody could have made.
#![no_main]

use libfuzzer_sys::fuzz_target;
use phclean_core::preview::{Preview, preview};
use phclean_testkit::World;
use std::path::PathBuf;
use std::sync::OnceLock;

fuzz_target!(|content: &[u8]| {
    static PLACE: OnceLock<(World, PathBuf)> = OnceLock::new();
    let (_, file) = PLACE.get_or_init(|| {
        let world = World::new();
        let file = world.file(world.home("a.txt"), b"");
        (world, file)
    });
    // Many copies, so that the end of the part that is read falls anywhere.
    let long: Vec<u8> = content.iter().copied().cycle().take(if content.first() == Some(&b'L') { 70_000 } else { content.len() }).collect();
    std::fs::write(file, &long).unwrap();
    match preview(file).unwrap() {
        Preview::Text { text, cut } => {
            assert!(text.len() <= 64 * 1024 && long.starts_with(text.as_bytes()) && !text.contains('\0'));
            assert_eq!(cut, text.len() < long.len());
        }
        Preview::Picture { bytes, kind } => {
            assert_eq!(bytes, long);
            assert!(["image/png", "image/jpeg", "image/gif", "image/webp"].contains(&kind));
        }
        Preview::Facts => {}
    }
});
