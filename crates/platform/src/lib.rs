//! Read-only access to files and facts about the system. Nothing here changes a file, and nothing here decides anything.
//! Design: docs/architecture/PLATFORM_ADAPTERS.md

mod folder;
mod places;
mod problem;
mod processes;
mod volumes;
#[cfg(windows)]
mod windows_parts;

pub use folder::{Entry, Folder, Identity, Kind, Meta, Purpose, Snapshot, Step, is_plain_name};
pub use places::{Base, Places};
pub use problem::{Problem, Result};
pub use processes::{Running, is_administrator, open_files};
pub use volumes::{Reach, Speed, Volume, VolumeFacts, volume_of, volumes};
#[cfg(windows)]
pub use windows_parts::{only_system_libraries, windows_program};

/// Parts that `phclean-clean` needs for its own system calls.
#[cfg(windows)]
pub mod win {
    pub use crate::folder::{info, open_name, problem, raw, stamp, status, wide_name};
}
#[cfg(unix)]
pub mod unix {
    pub use crate::folder::{plain, problem};
}
