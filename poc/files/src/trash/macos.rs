use objc2::rc::Retained;
use objc2_foundation::{NSFileManager, NSString, NSURL};
use std::path::{Path, PathBuf};

/// Moves an item to the Trash and returns its new place. On an error the item stays.
pub fn put(path: &Path) -> Result<PathBuf, String> {
    let text = path.to_str().ok_or("not valid Unicode")?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(text));
    let mut place: Option<Retained<NSURL>> = None;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, Some(&mut place))
        .map_err(|e| format!("{} {}: {}", e.domain(), e.code(), e.localizedDescription()))?;
    let place = place.and_then(|u| u.path()).ok_or("the system did not say where the item is")?;
    Ok(PathBuf::from(place.to_string()))
}
