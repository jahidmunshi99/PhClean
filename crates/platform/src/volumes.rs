use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Local,
    Network,
    /// The system did not say. Treated like a network volume when it comes to cleaning.
    Unknown,
}

/// What an open folder says about the volume it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeFacts {
    pub reach: Reach,
    pub read_only: bool,
    pub file_system: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    SolidState,
    HardDisk,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Volume {
    pub name: String,
    pub place: PathBuf,
    pub file_system: String,
    pub total: u64,
    pub available: u64,
    pub speed: Speed,
    pub removable: bool,
    pub read_only: bool,
}

impl Volume {
    /// False for volumes that only the system uses, for example its recovery, a program packed as a volume, or a second
    /// view of the same disk.
    pub fn is_for_people(&self) -> bool {
        let packed = ["squashfs", "overlay", "tmpfs", "devfs", "efivarfs", "nullfs", "autofs"].contains(&self.file_system.to_lowercase().as_str());
        let internal = ["/boot", "/efi", "/snap", "/var", "/run/lock", "/dev", "/System/Volumes", "/private/var"].iter().any(|p| self.place.starts_with(p));
        self.total > 0 && !packed && !internal
    }

    /// Folders that are read at the same time.
    pub fn workers(&self) -> usize {
        match self.speed {
            Speed::SolidState if !self.removable => std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 8),
            _ => 2,
        }
    }
}

/// All mounted volumes. Empty if the system does not answer.
pub fn volumes() -> Vec<Volume> {
    let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else { return Vec::new() };
    disks
        .iter()
        .map(|d| Volume {
            name: d.name().to_string_lossy().into_owned(),
            place: d.mount_point().to_path_buf(),
            file_system: d.file_system().to_string_lossy().into_owned(),
            total: d.total_space(),
            available: d.available_space(),
            speed: match d.kind() {
                sysinfo::DiskKind::SSD => Speed::SolidState,
                sysinfo::DiskKind::HDD => Speed::HardDisk,
                _ => Speed::Unknown,
            },
            removable: d.is_removable(),
            read_only: d.is_read_only(),
        })
        .collect()
}

/// The volume that holds this path, if the system lists it.
pub fn volume_of(path: &std::path::Path) -> Option<Volume> {
    volumes().into_iter().filter(|v| path.starts_with(&v.place)).max_by_key(|v| v.place.components().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_that_people_know() {
        let volume = |place: &str, file_system: &str, total| Volume {
            name: String::new(),
            place: place.into(),
            file_system: file_system.into(),
            total,
            available: 0,
            speed: Speed::Unknown,
            removable: false,
            read_only: false,
        };
        for (place, file_system) in
            [("/", "ext4"), ("/home", "btrfs"), ("/media/me/USB", "vfat"), ("/run/media/me/USB", "exfat"), ("/Volumes/Photos", "apfs"), ("C:\\", "NTFS")]
        {
            assert!(volume(place, file_system, 9).is_for_people(), "{place}");
        }
        for (place, file_system) in
            [("/boot/efi", "vfat"), ("/snap/firefox/1", "squashfs"), ("/run/user/1000", "tmpfs"), ("/System/Volumes/Data", "apfs"), ("/var/snap/x", "ext4")]
        {
            assert!(!volume(place, file_system, 9).is_for_people(), "{place}");
        }
        assert!(!volume("D:\\", "", 0).is_for_people(), "an empty drive for discs");
    }
}
