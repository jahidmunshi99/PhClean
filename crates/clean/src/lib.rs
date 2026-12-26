//! The only package that moves or removes files. Everything goes through `dir::Dir`, and every item needs the policy's permission.
//!
//! Design: docs/architecture/CLEANING_AND_TRASH.md
#![allow(clippy::disallowed_methods)]

mod db;
mod dir;
mod engine;
mod fence;
mod plan;
mod recovery;
mod restore;
mod run;
mod time;
pub mod trash;

pub use db::{Bundle, Db, Item, ItemState, Record, RunState, ScanSummary};
pub use engine::{Engine, EngineError, save_report};
#[cfg(debug_assertions)]
pub use fence::other_program;
pub use plan::{IfRefused, PlanError, PlanItem, PlanView, Selection};
pub use recovery::{Decision, Unfinished};
pub use restore::{Confirmation, Returned};
pub use run::RunResult;
