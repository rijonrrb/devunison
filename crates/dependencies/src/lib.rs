//! Read-only dependency inventory and planning. No project execution, network or writes.
mod bun_native;
mod composer_native;
pub use bun_native::BunSnapshot;
#[cfg(windows)]
mod contained_process;
mod extra_formats;
pub use composer_native::{ComposerPhar, ComposerSnapshot};
mod fs;
mod go_native;
mod installed;
pub use go_native::{GoCache, GoSnapshot, NativeModuleEdge};
mod inventory;
pub use installed::{InstalledCheck, LockInstalled};
mod lock_graph;
mod manifests;
mod model;
mod planner;
mod pnpm_native;
pub use pnpm_native::{PnpmEntry, PnpmSnapshot};
mod probe;
mod python_native;
pub use python_native::{PipEntry, PythonMetadataSnapshot};
mod resolver;
mod yarn_native;
pub use fs::analyze;
pub use inventory::discover;
pub use model::*;
pub use planner::{apply_framework_requirements, plan, preset_plan, targets, version_match};
pub use probe::{PreparedProbe, ProbeEvidence};
pub use resolver::{NpmSnapshot, ResolutionEvidence};
pub use yarn_native::{YarnEntry, YarnSnapshot};

#[cfg(test)]
mod tests;
