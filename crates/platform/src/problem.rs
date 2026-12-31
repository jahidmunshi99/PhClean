/// Every failure on a file. The codes are listed in docs/architecture/ARCHITECTURE.md#errors
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    #[error("PhClean has no permission here")]
    AccessDenied,
    #[error("another program is using this item")]
    InUse,
    #[error("the item is already gone")]
    NotFound,
    #[error("the item has changed since the scan")]
    Changed,
    #[error("a link was found where a file or folder was expected")]
    Link,
    #[error("the content is not on this computer")]
    CloudOnly,
    #[error("the system cannot put this item in the Trash")]
    TrashUnavailable,
    #[error("the disk is full")]
    DiskFull,
    #[error("the name cannot be used safely")]
    InvalidName,
    #[error("another item already has this name")]
    Exists,
    #[error("the item is on another volume")]
    OtherVolume,
    #[error("this volume offers no move that is safe against overwriting")]
    NoSafeMove,
    /// Another program swapped the item during the move. The different file is back at its place.
    #[error("another program replaced the item. Nothing was removed")]
    SwappedAndPutBack,
    /// The different file could not go back, because its place is taken. It is whole, in the staging folder.
    #[error("another program replaced the item. The replaced file is kept in the PhClean folder")]
    SwappedAndKept,
    /// The user chose how deep a scan goes.
    #[error("this folder is deeper than the scan goes")]
    TooDeep,
    #[error("the system reported error {0}")]
    System(i64),
}

impl Problem {
    pub fn code(&self) -> &'static str {
        match self {
            Problem::AccessDenied => "ACCESS_DENIED",
            Problem::InUse => "IN_USE",
            Problem::NotFound => "NOT_FOUND",
            Problem::Changed => "CHANGED",
            Problem::Link => "LINK",
            Problem::CloudOnly => "CLOUD_ONLY",
            Problem::TrashUnavailable => "TRASH_UNAVAILABLE",
            Problem::DiskFull => "DISK_FULL",
            Problem::InvalidName => "INVALID_PATH",
            Problem::Exists => "EXISTS",
            Problem::OtherVolume => "OTHER_VOLUME",
            Problem::NoSafeMove => "NO_SAFE_MOVE",
            Problem::SwappedAndPutBack => "SWAPPED",
            Problem::SwappedAndKept => "SWAPPED_KEPT",
            Problem::TooDeep => "TOO_DEEP",
            Problem::System(_) => "IO",
        }
    }
}

pub type Result<T> = std::result::Result<T, Problem>;

impl From<std::io::Error> for Problem {
    fn from(e: std::io::Error) -> Problem {
        use std::io::ErrorKind::*;
        match e.kind() {
            NotFound => Problem::NotFound,
            PermissionDenied => Problem::AccessDenied,
            AlreadyExists => Problem::Exists,
            StorageFull | QuotaExceeded => Problem::DiskFull,
            ResourceBusy | ExecutableFileBusy => Problem::InUse,
            CrossesDevices => Problem::OtherVolume,
            _ => Problem::System(e.raw_os_error().unwrap_or(0).into()),
        }
    }
}
