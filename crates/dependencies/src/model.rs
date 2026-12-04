use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ecosystem {
    Node,
    Php,
    Python,
    Rust,
    Go,
    Java,
    Dotnet,
    Dart,
    Ruby,
    Native,
    Container,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Runtime,
    Tool,
    Extension,
    Direct,
    Dev,
    Optional,
    Peer,
    Build,
    Indirect,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Requirement {
    pub module: String,
    pub ecosystem: Ecosystem,
    pub kind: Kind,
    pub name: String,
    pub constraint: String,
    pub source: String,
    pub conditional: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Locked {
    pub module: String,
    pub ecosystem: Ecosystem,
    pub name: String,
    pub version: String,
    pub locator: String,
    pub source: String,
    pub dependencies: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub from: String,
    pub dependency: String,
    pub candidate: Option<String>,
    pub status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub path: String,
    pub format: String,
    pub status: String,
    pub bytes: u64,
    pub sha256: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub module: String,
    pub code: String,
    pub severity: String,
    pub message: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Analysis {
    pub root: String,
    pub script_names: std::collections::BTreeMap<String, Vec<String>>,
    pub artisan_modules: Vec<String>,
    pub files: Vec<Manifest>,
    pub installed: Vec<crate::installed::InstalledCheck>,
    #[serde(default)]
    pub lock_installed: Vec<crate::installed::LockInstalled>,
    #[serde(default)]
    pub lock_installed_partial: bool,
    pub requirements: Vec<Requirement>,
    pub locked: Vec<Locked>,
    pub lock_roots: Vec<String>,
    pub edges: Vec<GraphEdge>,
    #[serde(skip)]
    pub(crate) edge_budget_used: usize,
    pub issues: Vec<Issue>,
    pub frameworks: Vec<String>,
    pub truncated: bool,
    pub elapsed_ms: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub tool: String,
    pub path: String,
    pub architecture: Option<String>,
    pub version: Option<String>,
    pub evidence: String,
    pub wrapper: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub candidates: Vec<Candidate>,
    pub probes: Vec<crate::probe::ProbeEvidence>,
    pub searched_dirs: usize,
    pub native_architecture: Option<String>,
    pub service_scan_complete: bool,
    pub service_candidates: usize,
    pub truncated: bool,
    pub elapsed_ms: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Match {
    Match,
    Mismatch,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCheck {
    pub module: String,
    pub tool: String,
    pub requirement: String,
    pub status: String,
    pub candidate_count: usize,
    pub explanation: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub module: String,
    pub manager: String,
    pub action: String,
    pub lock_policy: String,
    pub preview: Option<String>,
    pub risk: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Plan {
    pub instructions: Vec<ProjectInstruction>,
    pub checks: Vec<ToolCheck>,
    pub steps: Vec<PlanStep>,
    pub issues: Vec<Issue>,
    pub executable: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    pub id: String,
    pub category: String,
    pub language: String,
    pub name: String,
    pub tools: Vec<String>,
    pub provider: Option<String>,
    pub framework_provider: Option<String>,
    pub profile: Option<String>,
    pub notes: String,
}
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "Select an existing local project directory (not a drive root or linked/network folder)."
    )]
    InvalidRoot,
    #[error("Project selection is outside the supported safe filesystem scope.")]
    UnsafePath,
    #[error("Project analysis unavailable.")]
    Unavailable,
}
pub(crate) const MAX_REQUIREMENTS: usize = 12000;
pub(crate) const MAX_LOCKED: usize = 12000;
pub(crate) fn issue(a: &mut Analysis, module: &str, code: &str, severity: &str, message: &str) {
    if a.issues.len() < 1000 {
        a.issues.push(Issue {
            module: module.into(),
            code: code.into(),
            severity: severity.into(),
            message: message.into(),
        })
    } else {
        a.truncated = true
    }
}
pub(crate) fn safe_name(s: &str) -> Option<String> {
    if s.is_empty()
        || s.len() > 180
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"@/_.-:+".contains(&b))
        || s.contains("://")
        || s.contains("..")
        || s.contains('@') && !s.starts_with('@')
    {
        return None;
    }
    Some(s.to_owned())
}
/// Do not surface URL credentials, paths, environment variable values, or arbitrary script text.
pub(crate) fn safe_constraint(s: &str) -> String {
    let s = s.trim();
    if s.len() > 180
        || s.contains("://")
        || s.contains('@')
        || s.contains('/')
        || s.contains('\\')
        || s.contains('$')
        || s.contains(':')
        || s.contains(';')
        || s.contains('#')
        || s.contains('=') && s.contains("token")
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" ._+-~^<>=!*,|()[]".contains(&b))
    {
        return "(complex or private reference; review locally)".into();
    }
    if s.is_empty() {
        "*".into()
    } else {
        s.into()
    }
}
// The parser helper carries explicit source and ecosystem provenance.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_req(
    a: &mut Analysis,
    module: &str,
    e: Ecosystem,
    k: Kind,
    n: &str,
    v: &str,
    source: &str,
    conditional: bool,
) {
    if a.requirements.len() >= MAX_REQUIREMENTS {
        a.truncated = true;
        return;
    }
    if let Some(name) = safe_name(n) {
        a.requirements.push(Requirement {
            module: module.into(),
            ecosystem: e,
            kind: k,
            name,
            constraint: safe_constraint(v),
            source: source.into(),
            conditional,
        })
    } else {
        issue(
            a,
            module,
            "unrecognized_name",
            "review",
            "A dependency name was outside the safe display grammar.",
        )
    }
}
pub(crate) fn add_locked(a: &mut Analysis, mut row: Locked) {
    if a.locked.len() >= MAX_LOCKED {
        a.truncated = true;
        return;
    }
    let Some(name) = safe_name(&row.name) else {
        return;
    };
    row.name = name;
    row.version = safe_constraint(&row.version);
    row.dependencies = row
        .dependencies
        .iter()
        .filter_map(|s| safe_name(s))
        .take(256)
        .collect();
    row.dependencies.sort();
    row.dependencies.dedup();
    let remaining = 30000usize.saturating_sub(a.edge_budget_used);
    if row.dependencies.len() > remaining {
        row.dependencies.truncate(remaining);
        a.truncated = true
    }
    a.edge_budget_used += row.dependencies.len();
    a.locked.push(row)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInstruction {
    pub module: String,
    pub action: String,
    pub command: String,
    pub caution: String,
}
