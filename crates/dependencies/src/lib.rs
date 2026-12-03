//! Read-only dependency inventory and planning. No project execution, network or writes.
mod extra_formats;
mod fs;
mod inventory;
mod manifests;
mod model;
mod planner;
pub use fs::analyze;
pub use inventory::discover;
pub use model::*;
pub use planner::{plan, preset_plan, targets, version_match};

#[cfg(test)]
mod tests;
