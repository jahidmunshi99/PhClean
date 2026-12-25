//! Everything PhClean finds out about files. Nothing here changes one.
#![forbid(unsafe_code)]

pub mod analysis;
pub mod duplicates;
pub mod export;
mod pattern;
pub mod preview;
pub mod rules;
pub mod scan;
pub mod tree;

pub use pattern::matches;
