//! Other programs write into the Trash too. A broken or hostile note must not stop PhClean or name a place outside its volume.
#![no_main]

use libfuzzer_sys::fuzz_target;
use phclean_clean::trash::{Bin, SystemBin};
use phclean_testkit::World;
use std::path::{Component, PathBuf};
use std::sync::OnceLock;

struct Bins {
    home: PathBuf,
    other: PathBuf,
    top: PathBuf,
    bin: SystemBin,
    _world: World,
}

fuzz_target!(|note: &[u8]| {
    static BINS: OnceLock<Bins> = OnceLock::new();
    let b = BINS.get_or_init(|| {
        let world = World::new();
        let top = world.places.root.join("usb");
        let home = world.places.own.parent().unwrap().join("Trash");
        let user = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(world.area.root()).unwrap());
        let other = top.join(format!(".Trash-{user}"));
        for trash in [&home, &other] {
            world.file(trash.join("files/a"), b"x");
            world.file(trash.join("info/a.trashinfo"), b"");
        }
        Bins { home, other, bin: SystemBin::new(&world.places).with_volumes(vec![top.clone()]), top, _world: world }
    });
    for trash in [&b.home, &b.other] {
        std::fs::write(trash.join("info/a.trashinfo"), note).unwrap();
    }
    let all = b.bin.list().unwrap();
    assert_eq!(all.len(), 2);
    for item in all {
        let Some(from) = item.from else { continue };
        assert!(from.is_absolute() && !from.components().any(|c| c == Component::ParentDir), "{}", from.display());
        assert!(item.place.starts_with(&b.home) || from.starts_with(&b.top), "{} leaves its volume", from.display());
    }
});
