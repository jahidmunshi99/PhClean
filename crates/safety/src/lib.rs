//! The one place that decides whether PhClean may remove an item. The default answer is refuse.
//!
//! The written policy is docs/architecture/CLEANING_SAFETY_POLICY.md. A change here needs a change there, and the owner's approval.
#![forbid(unsafe_code)]

mod names;
mod policy;
mod protected;
mod reason;

pub use names::{is_sensitive, is_unclear};
pub use policy::{Allowed, CACHE_FOLDERS, Class, Method, Place, Policy, Returnable, Scope, Tool};
pub use reason::Reason;

/// Goes up with every change of the policy. Saved with each cleaning.
pub const POLICY_VERSION: u32 = 1;

/// PhClean's folder on volumes other than the one of the home folder starts with this name.
pub const STAGING: &str = ".phclean-staging";
