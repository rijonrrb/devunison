//! Read-only dependency inventory and planning. No project execution, network or writes.
mod extra_formats;
mod fs;
mod installed;
mod inventory;
pub use installed::InstalledCheck;
mod manifests;
mod model;
mod planner;
mod probe;
mod resolver;
pub use fs::analyze;
pub use inventory::discover;
pub use model::*;
pub use planner::{plan, preset_plan, targets, version_match};
pub use probe::{PreparedProbe, ProbeEvidence};
pub use resolver::{NpmSnapshot, ResolutionEvidence};

#[cfg(test)]
mod tests;
