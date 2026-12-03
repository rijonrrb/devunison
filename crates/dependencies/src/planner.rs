use crate::model::*;
use std::collections::BTreeSet;
use Ecosystem::*;
use Kind::*;
fn norm_version(v: &str) -> Option<semver::Version> {
    let v = v.trim().trim_start_matches('v');
    if v.is_empty() {
        return None;
    }
    let p = v.split('.').count();
    let s = if v.bytes().all(|b| b.is_ascii_digit() || b == b'.') && p < 3 {
        format!("{v}{}", ".0".repeat(3 - p))
    } else {
        v.to_owned()
    };
    semver::Version::parse(&s).ok()
}
pub fn version_match(e: Ecosystem, constraint: &str, version: &str) -> Match {
    let c = constraint.trim();
    if c == "*" {
        return Match::Match;
    }
    if c.len() > 180 || version.len() > 100 || c.starts_with('(') {
        return Match::Unknown;
    }
    let value = match e {
        Node | Dart => {
            if e == Dart && c.contains("any") {
                return Match::Unknown;
            }
            let Ok(v) = version
                .trim_start_matches('v')
                .parse::<node_semver::Version>()
            else {
                return Match::Unknown;
            };
            let Ok(r) = c.parse::<node_semver::Range>() else {
                return Match::Unknown;
            };
            Some(v.satisfies(&r))
        }
        Python => {
            let Ok(v) = version.parse::<pep440_rs::Version>() else {
                return Match::Unknown;
            };
            let normalized = if c.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                format!("=={c}.*")
            } else {
                c.to_owned()
            };
            let Ok(r) = normalized.parse::<pep440_rs::VersionSpecifiers>() else {
                return Match::Unknown;
            };
            Some(r.contains(&v))
        }
        Rust => {
            let Some(v) = norm_version(version) else {
                return Match::Unknown;
            };
            if c.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                norm_version(c).map(|p| v == p)
            } else {
                semver::VersionReq::parse(c).ok().map(|r| r.matches(&v))
            }
        }
        Go | Java => {
            let Some(v) = norm_version(version) else {
                return Match::Unknown;
            };
            if let Some(min) = c.strip_prefix(">=") {
                norm_version(min).map(|p| v >= p)
            } else {
                norm_version(c).map(|p| v == p)
            }
        }
        Php => {
            // Conservative subset: no stability flags, aliases, tilde/hyphen/wildcards or unrecognized syntax.
            let Some(v) = norm_version(version) else {
                return Match::Unknown;
            };
            if c.contains("~")
                || c.contains('*')
                || c.contains(" - ")
                || c.contains('@')
                || c.contains('-')
            {
                return Match::Unknown;
            }
            let mut result = false;
            for branch in c.split("||") {
                let mut pass = true;
                let mut any = false;
                for part in branch
                    .split(|ch: char| ch == ',' || ch.is_whitespace())
                    .filter(|p| !p.is_empty())
                {
                    any = true;
                    if let Some(p) = part.strip_prefix('^') {
                        let Some(p) = norm_version(p) else {
                            return Match::Unknown;
                        };
                        let hi = if p.major > 0 {
                            semver::Version::new(p.major.saturating_add(1), 0, 0)
                        } else if p.minor > 0 {
                            semver::Version::new(0, p.minor.saturating_add(1), 0)
                        } else {
                            semver::Version::new(0, 0, p.patch.saturating_add(1))
                        };
                        pass &= v >= p && v < hi
                    } else if let Some((op, n)) = [">=", "<=", ">", "<", "="]
                        .into_iter()
                        .find_map(|op| part.strip_prefix(op).map(|n| (op, n)))
                    {
                        let Some(p) = norm_version(n) else {
                            return Match::Unknown;
                        };
                        pass &= match op {
                            ">=" => v >= p,
                            "<=" => v <= p,
                            ">" => v > p,
                            "<" => v < p,
                            _ => v == p,
                        }
                    } else {
                        let Some(p) = norm_version(part) else {
                            return Match::Unknown;
                        };
                        pass &= v == p
                    }
                }
                if !any {
                    return Match::Unknown;
                }
                result |= pass
            }
            Some(result)
        }
        _ => None,
    };
    match value {
        Some(true) => Match::Match,
        Some(false) => Match::Mismatch,
        None => Match::Unknown,
    }
}
fn issue_out(out: &mut Plan, module: &str, code: &str, severity: &str, message: &str) {
    if out.issues.len() < 1000 {
        out.issues.push(Issue {
            module: module.into(),
            code: code.into(),
            severity: severity.into(),
            message: message.into(),
        })
    }
}
fn candidate_check(r: &Requirement, inv: &Inventory) -> ToolCheck {
    let found: Vec<_> = inv
        .candidates
        .iter()
        .filter(|c| c.tool == r.name || r.name == "dotnet" && c.tool == "dotnet-sdk")
        .collect();
    let mut known = 0usize;
    let mut matches = 0usize;
    for c in &found {
        if let Some(v) = &c.version {
            if r.name == "dotnet" || r.kind == Extension {
                continue;
            }
            match version_match(r.ecosystem, &r.constraint, v) {
                Match::Match => {
                    known += 1;
                    matches += 1
                }
                Match::Mismatch => known += 1,
                Match::Unknown => {}
            }
        }
    }
    let architecture_conflict = inv.native_architecture.as_ref().is_some_and(|native| {
        !found.is_empty()
            && found
                .iter()
                .all(|c| c.architecture.as_ref().is_some_and(|a| a != native))
    });
    // A successful approved diagnostic is scoped to that executable and probe environment,
    // not an assertion of the shell's active runtime or every project configuration.
    let probe_match = inv.probes.iter().any(|p| {
        p.status == "verified"
            && p.tool == r.name
            && p.version
                .as_ref()
                .is_some_and(|v| version_match(r.ecosystem, &r.constraint, v) == Match::Match)
    });
    let php_probes: Vec<_> = inv
        .probes
        .iter()
        .filter(|p| p.tool == "php" && p.mode == "configured" && p.status == "verified")
        .collect();
    let extension = r.name.strip_prefix("ext-");
    let ext_loaded = r.kind == Extension
        && php_probes.iter().any(|p| {
            extension.is_some_and(|n| {
                p.extensions.iter().any(|x| x == n)
                    && (r.constraint == "*"
                        || p.extension_versions
                            .get(n)
                            .is_some_and(|v| version_match(Php, &r.constraint, v) == Match::Match))
            })
        });
    let ext_absent = r.kind == Extension
        && !php_probes.is_empty()
        && extension.is_some_and(|n| {
            php_probes
                .iter()
                .all(|p| !p.extensions.iter().any(|x| x == n))
        });
    let probe_mismatch = r.kind != Extension
        && inv.probes.iter().any(|p| {
            p.status == "verified"
                && p.tool == r.name
                && p.version.as_ref().is_some_and(|v| {
                    version_match(r.ecosystem, &r.constraint, v) == Match::Mismatch
                })
        });
    let (status, explanation) = if r.conditional {
        (
            "conditional_review",
            "Conditional/target/transitive constraint; native environment selection required.",
        )
    } else if ext_loaded {
        ("probe_match","Extension loaded and declared supported version constraint matched in an approved default configured PHP CLI probe. Project/SAPI selection remains unverified.")
    } else if probe_match && !architecture_conflict && r.kind != Extension {
        ("probe_match","A user-approved executable returned a matching runtime version in a clean diagnostic environment; project selection remains separate.")
    } else if ext_absent {
        ("probe_not_loaded","Extension absent from the tested configured PHP CLI; other PHP installations and SAPIs may differ.")
    } else if probe_mismatch && !probe_match {
        ("probe_mismatch","An approved executable returned a version that does not meet this requirement. Other installations remain unverified.")
    } else if r.kind == Extension {
        (
            "unverified",
            "A DLL may be available, but loaded PHP extensions and ABI were not verified.",
        )
    } else if found.is_empty() {
        (
            "not_found",
            "Not found in bounded PATH/known-location scan. It may exist elsewhere.",
        )
    } else if architecture_conflict {
        ("architecture_review","Only non-native executable architectures found. OS emulation and ABI support require review.")
    } else if r.constraint == "*" {
        ("detected","Candidate found; executable identity, effective environment and readiness not verified.")
    } else if matches > 0 {
        ("metadata_match","At least one passive version candidate meets this constraint; active runtime and trust still unverified.")
    } else if known == found.len() {
        (
            "metadata_mismatch",
            "All known scanned candidates fail this constraint; other installations may exist.",
        )
    } else {
        (
            "unverified",
            "Version grammar or candidate metadata is incomplete; no compatibility claim.",
        )
    };
    ToolCheck {
        module: r.module.clone(),
        tool: r.name.clone(),
        requirement: r.constraint.clone(),
        status: status.into(),
        candidate_count: found.len(),
        explanation: explanation.into(),
    }
}
fn module_of(p: &str) -> &str {
    p.rsplit_once('/').map(|(m, _)| m).unwrap_or(".")
}
fn filename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}
fn ancestors(m: &str) -> Vec<&str> {
    let mut out = vec![m];
    let mut x = m;
    while let Some((p, _)) = x.rsplit_once('/') {
        out.push(p);
        x = p
    }
    if m != "." {
        out.push(".")
    }
    out
}
fn lock_in(a: &Analysis, m: &str, names: &[&str]) -> Option<(String, String)> {
    for module in ancestors(m) {
        for file in &a.files {
            if module_of(&file.path) == module
                && names.contains(&filename(&file.path))
                && file.status == "parsed"
            {
                return Some((module.into(), filename(&file.path).into()));
            }
        }
    }
    None
}
fn step(
    out: &mut Plan,
    m: &str,
    manager: &str,
    action: &str,
    policy: &str,
    preview: Option<&str>,
    risk: &str,
) {
    out.steps.push(PlanStep {
        module: m.into(),
        manager: manager.into(),
        action: action.into(),
        lock_policy: policy.into(),
        preview: preview.map(str::to_owned),
        risk: risk.into(),
    })
}
fn infer(
    a: &Analysis,
    m: &str,
    e: Ecosystem,
    out: &mut Plan,
    inv: &Inventory,
    extra: &mut Vec<Requirement>,
) {
    let add = |extra: &mut Vec<Requirement>, name: &str| {
        extra.push(Requirement {
            module: m.into(),
            ecosystem: e,
            kind: Tool,
            name: name.into(),
            constraint: "*".into(),
            source: "planner".into(),
            conditional: false,
        })
    };
    match e {
        Node => {
            let locks = [
                (
                    "npm",
                    ["package-lock.json", "npm-shrinkwrap.json"].as_slice(),
                ),
                ("pnpm", ["pnpm-lock.yaml"].as_slice()),
                ("yarn", ["yarn.lock"].as_slice()),
                ("bun", ["bun.lock", "bun.lockb"].as_slice()),
            ];
            let local: BTreeSet<_> = a
                .files
                .iter()
                .filter(|f| module_of(&f.path) == m)
                .map(|f| filename(&f.path))
                .collect();
            let present: Vec<_> = locks
                .iter()
                .filter(|(_, names)| names.iter().any(|n| local.contains(n)))
                .map(|(manager, _)| *manager)
                .collect();
            let pin = a
                .requirements
                .iter()
                .find(|r| {
                    r.module == m
                        && r.source.ends_with("package.json")
                        && r.kind == Tool
                        && matches!(r.name.as_str(), "npm" | "pnpm" | "yarn" | "bun")
                        && r.constraint != "*"
                })
                .map(|r| r.name.as_str());
            if present.len() > 1
                || pin.is_some_and(|x| !present.is_empty() && !present.contains(&x))
            {
                issue_out(out,m,"manager_conflict","blocker","Multiple package manager lockfiles or manager pin/lock disagreement. Choose and verify the intended manager; do not delete lockfiles.");
                return;
            }
            let manager = pin.or_else(|| present.first().copied()).or_else(|| {
                locks
                    .iter()
                    .find(|(_, names)| lock_in(a, m, names).is_some())
                    .map(|(n, _)| *n)
            });
            let Some(manager) = manager else {
                issue_out(out,m,"choose_manager","review","No authoritative Node package manager pin or lockfile. Select a manager before creating a new lock.");
                return;
            };
            add(extra, manager);
            let names = locks.iter().find(|(n, _)| *n == manager).unwrap().1;
            let lock = lock_in(a, m, names);
            if let Some((owner, _)) = &lock {
                if owner != m {
                    issue_out(out,m,"ancestor_lock","review","Ancestor lockfile found; workspace membership and root install scope must be validated.")
                }
            }
            let preview = if lock.is_some() {
                match manager {
                    "npm" => Some("npm ci --ignore-scripts"),
                    "pnpm" => Some("pnpm install --frozen-lockfile --ignore-scripts"),
                    "yarn" => None,
                    "bun" => None,
                    _ => None,
                }
            } else {
                None
            };
            step(out,m,manager,"Review manifest/lock consistency and resolve using the native manager",if lock.is_some(){"Preserve existing lock; native manager must verify sync"}else{"No verified lock; creation requires separate approval"},preview,"Install scripts, plugins, private registries and workspace membership require trust. npm ci replaces node_modules. No command is executable in Phase 5.");
        }
        Php => {
            add(extra, "composer");
            let lock = lock_in(a, m, &["composer.lock"]);
            step(out,m,"composer","Validate lock and actual platform requirements",if lock.is_some(){"Preserve composer.lock; validate before install"}else{"No verified lock; new resolution requires approval"},lock.map(|_|"composer install --no-plugins --no-scripts --no-interaction"),"Review project scripts, plugins and repositories. Platform overrides and unloaded extensions must not be bypassed.");
        }
        Python => {
            let (manager, lock, preview) = if lock_in(a, m, &["uv.lock"]).is_some() {
                ("uv", true, Some("uv sync --locked --no-install-project"))
            } else if lock_in(a, m, &["poetry.lock"]).is_some() {
                ("poetry", true, None)
            } else if lock_in(a, m, &["Pipfile.lock"]).is_some() {
                ("pipenv", true, None)
            } else {
                ("pip", false, None)
            };
            add(extra, manager);
            step(out,m,manager,"Create isolated environment only after approval; review markers, hashes and build backends",if lock{"Preserve lock; verify native resolution"}else{"requirements/pyproject are not a universal lock; review pins and resolution"},preview,"Build backends and packages may execute code; no dry-run/build/installation during analysis.");
        }
        Rust => {
            add(extra, "cargo");
            let l = lock_in(a, m, &["Cargo.lock"]).is_some();
            step(out,m,"cargo","Validate workspace, toolchain and selected lock graph",if l{"Preserve Cargo.lock"}else{"No verified lock; creation requires approval"},if l{Some("cargo fetch --locked")}else{None},"Review config, git sources, feature/target selection and build scripts; no cargo execution.");
        }
        Go => step(
            out,
            m,
            "go",
            "Review go.mod/go.sum and toolchain selection",
            "go.sum is not a lockfile; native readonly verification and diff required",
            None,
            "Go may download a toolchain or modify checksums; require explicit permission.",
        ),
        Java => {
            let gradle = a.files.iter().any(|f| {
                module_of(&f.path) == m
                    && matches!(
                        filename(&f.path),
                        "build.gradle"
                            | "build.gradle.kts"
                            | "settings.gradle"
                            | "settings.gradle.kts"
                    )
            });
            let manager = if gradle { "gradle" } else { "maven" };
            add(extra, manager);
            step(
                out,
                m,
                manager,
                "Resolve JDK, build tool and wrapper trust",
                "No universal lock guarantee; inspect native model after trust",
                None,
                "Build DSL, Maven extensions/plugins and wrappers can execute arbitrary code.",
            );
        }
        Dotnet => {
            add(extra, "dotnet");
            let l = lock_in(a, m, &["packages.lock.json"]).is_some();
            step(out,m,"dotnet","Validate SDK selection, targets, NuGet and restore graph",if l{"Preserve packages.lock.json with native locked mode"}else{"No verified lock; restore may write new state"},if l{Some("dotnet restore --locked-mode")}else{None},"MSBuild evaluation can execute imported targets; user approval and isolated execution required.");
        }
        Dart => {
            let flutter = a
                .requirements
                .iter()
                .any(|r| r.module == m && r.name == "flutter");
            let manager = if flutter { "flutter" } else { "dart" };
            let l = lock_in(a, m, &["pubspec.lock"]).is_some();
            step(
                out,
                m,
                manager,
                "Validate SDK and pub dependencies",
                if l {
                    "Preserve lock; verify enforce-lockfile support"
                } else {
                    "No verified lock; new resolution requires approval"
                },
                None,
                "Flutter/pub may download artifacts and change project metadata. No execution.",
            );
        }
        Ruby => {
            add(extra, "bundler");
            step(
                out,
                m,
                "bundler",
                "Validate Ruby and native Bundler lock",
                "Review Gemfile.lock and frozen mode",
                None,
                "Gemfile is executable Ruby; do not evaluate an untrusted project.",
            );
        }
        Native => step(
            out,
            m,
            "native build tools",
            "Review compilers, CMake generator, SDK and package manager",
            "Native tool-specific lock policy",
            None,
            "Build scripts and generated configurations are executable; no evaluation.",
        ),
        Container => step(
            out,
            m,
            "docker / podman",
            "Review image sources, build context and services",
            "Images require digest pinning for reproducibility",
            None,
            "Build and Compose can mount host files, expose ports and execute untrusted images.",
        ),
        Other => {
            let _ = inv;
            step(
                out,
                m,
                "manual",
                "Resolve ecosystem-specific tooling",
                "Unknown",
                None,
                "No verified native manager adapter for this configuration.",
            )
        }
    }
}
fn execution_guidance(a: &Analysis, out: &mut Plan) {
    if a.truncated
        || out
            .issues
            .iter()
            .any(|i| i.severity == "blocker" || i.severity == "error")
    {
        return;
    }
    for (module, scripts) in &a.script_names {
        let mut managers = out
            .steps
            .iter()
            .filter(|s| {
                s.module == *module && matches!(s.manager.as_str(), "npm" | "pnpm" | "yarn" | "bun")
            })
            .map(|s| s.manager.as_str());
        let Some(manager) = managers.next() else {
            continue;
        };
        if managers.any(|m| m != manager) {
            continue;
        }
        if out.issues.iter().any(|i| {
            i.module == *module
                && matches!(
                    i.code.as_str(),
                    "ancestor_lock" | "choose_manager" | "manager_conflict"
                )
        }) {
            continue;
        }
        for (name, action) in [
            ("build", "Build the project (if required)"),
            ("dev", "Start the development server"),
            ("start", "Start the application"),
            ("test", "Run project tests"),
        ] {
            if scripts.iter().any(|s| s == name) {
                if out.instructions.len() >= 200 {
                    return;
                }
                out.instructions.push(ProjectInstruction{module:module.clone(),action:action.into(),command:format!("{manager} run {name}"),caution:"Declared script name only. Review the actual script, install dependencies first, and configure required environment/services. This command has not been executed.".into()})
            }
        }
    }
    for module in &a.artisan_modules {
        if a.requirements.iter().any(|r| {
            r.module == *module
                && r.name == "laravel/framework"
                && r.ecosystem == Php
                && r.kind == Direct
        }) {
            if out.instructions.len() >= 200 {
                return;
            }
            out.instructions.push(ProjectInstruction{module:module.clone(),action:"Start the Laravel local development server".into(),command:"php artisan serve".into(),caution:"Artisan file and Laravel dependency found. Install packages and review .env, APP_KEY, database and project instructions first. Do not automatically migrate or execute untrusted code.".into()});
        }
    }
}

pub fn plan(a: &Analysis, inv: &Inventory) -> Plan {
    let mut out = Plan {
        issues: a.issues.clone(),
        ..Default::default()
    };
    let mut reqs: Vec<_> = a
        .requirements
        .iter()
        .filter(|r| matches!(r.kind, Runtime | Tool | Extension))
        .cloned()
        .collect();
    let mut groups = Vec::<(String, Ecosystem)>::new();
    for r in &a.requirements {
        if !groups
            .iter()
            .any(|(m, e)| m == &r.module && *e == r.ecosystem)
        {
            groups.push((r.module.clone(), r.ecosystem))
        }
    }
    for (m, e) in groups {
        infer(a, &m, e, &mut out, inv, &mut reqs)
    }
    // Compare lock-declared Node root dependencies against the manifest, not arbitrary nested locked versions.
    for r in a.requirements.iter().filter(|r| {
        r.ecosystem == Node
            && r.source.ends_with("package.json")
            && matches!(r.kind, Direct | Dev | Optional | Peer)
    }) {
        let locks: Vec<_> = a
            .requirements
            .iter()
            .filter(|l| {
                l.module == r.module
                    && l.ecosystem == Node
                    && l.name == r.name
                    && l.kind == r.kind
                    && (l.source.ends_with("package-lock.json")
                        || l.source.ends_with("npm-shrinkwrap.json"))
            })
            .collect();
        let has_root = a.lock_roots.iter().any(|p| module_of(p) == r.module);
        if has_root && (locks.is_empty() || locks.iter().all(|l| l.constraint != r.constraint)) {
            issue_out(&mut out,&r.module,"manifest_lock_delta","blocker","Node manifest and lock root declaration disagree. Native locked install must reject or require explicit review.");
        }
    }
    // Pins are checked against requirements within the same module only.
    for pin in a.requirements.iter().filter(|r| {
        matches!(
            filename(&r.source),
            ".nvmrc" | ".node-version" | ".python-version"
        ) && !r.conditional
    }) {
        if let Some(v) = norm_version(&pin.constraint) {
            if pin.constraint.split('.').count() != 3 {
                continue;
            }
            for other in a.requirements.iter().filter(|r| {
                r.module == pin.module
                    && r.name == pin.name
                    && r.source != pin.source
                    && !r.conditional
                    && r.kind == Runtime
            }) {
                if version_match(other.ecosystem, &other.constraint, &v.to_string())
                    == Match::Mismatch
                {
                    issue_out(&mut out,&pin.module,"runtime_pin_conflict","blocker","Exact runtime pin conflicts with another declared requirement in the same module.")
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    for r in reqs {
        let key = (
            r.module.clone(),
            r.name.clone(),
            r.constraint.clone(),
            r.conditional,
        );
        if seen.insert(key) {
            out.checks.push(candidate_check(&r, inv))
        }
    }
    execution_guidance(a, &mut out);
    out.executable = false;
    out
}
#[allow(clippy::too_many_arguments)]
fn t(
    id: &str,
    category: &str,
    language: &str,
    name: &str,
    tools: &[&str],
    provider: Option<&str>,
    profile: Option<&str>,
    notes: &str,
) -> Target {
    Target {
        id: id.into(),
        category: category.into(),
        language: language.into(),
        name: name.into(),
        tools: tools.iter().map(|x| x.to_string()).collect(),
        provider: provider.map(str::to_owned),
        framework_provider: match id {
            "react" => Some("meta_react"),
            "nextjs" => Some("meta_nextjs"),
            "vue" => Some("meta_vue"),
            "nuxt" => Some("meta_nuxt"),
            "angular" => Some("meta_angular"),
            "svelte" => Some("meta_svelte"),
            "sveltekit" => Some("meta_sveltekit"),
            "express" => Some("meta_express"),
            "nest" => Some("meta_nestjs"),
            "laravel" => Some("meta_laravel"),
            "symfony" => Some("meta_symfony"),
            "codeigniter" => Some("meta_codeigniter"),
            "django" => Some("meta_django"),
            "flask" => Some("meta_flask"),
            "fastapi" => Some("meta_fastapi"),
            "pytorch" => Some("meta_pytorch"),
            "tensorflow" => Some("meta_tensorflow"),
            "keras" => Some("meta_keras"),
            "axum" => Some("meta_axum"),
            "actix" => Some("meta_actix_web"),
            "rocket" => Some("meta_rocket"),
            "tauri" => Some("meta_tauri"),
            "electron" => Some("meta_electron"),
            "react-native" => Some("meta_react_native"),
            "java" => Some("meta_spring_boot"),
            "asp-net-core" => Some("meta_asp_net_core"),
            "gin" => Some("meta_gin"),
            "fiber" => Some("meta_fiber"),
            _ => None,
        }
        .map(str::to_owned),
        profile: profile.map(str::to_owned),
        notes: notes.into(),
    }
}
pub fn targets() -> Vec<Target> {
    vec![
t("nextjs","Web","JavaScript / TypeScript","Next.js",&["node","npm"],Some("node"),Some("node-windows"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("nuxt","Web","JavaScript / TypeScript","Nuxt",&["node","npm"],Some("node"),Some("node-windows"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("sveltekit","Web","JavaScript / TypeScript","SvelteKit",&["node","npm"],Some("node"),Some("node-windows"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("express","Backend","TypeScript","Express.js",&["node","npm"],Some("node"),Some("node-windows"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("laravel","Backend","PHP","Laravel",&["php","composer"],Some("php"),Some("php-83"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("symfony","Backend","PHP","Symfony",&["php","composer"],Some("php"),Some("php-83"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("codeigniter","Backend","PHP","CodeIgniter",&["php","composer"],Some("php"),Some("php-83"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("django","Backend","Python","Django",&["python","pip"],Some("python"),Some("python-314"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("flask","Backend","Python","Flask",&["python","pip"],Some("python"),Some("python-314"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("fastapi","Backend","Python","FastAPI",&["python","pip"],Some("python"),Some("python-314"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("pytorch","AI / Data","Python","PyTorch",&["python","pip"],Some("python"),Some("ai-8gb"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("tensorflow","AI / Data","Python","TensorFlow",&["python","pip"],Some("python"),Some("ai-8gb"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("keras","AI / Data","Python","Keras",&["python","pip"],Some("python"),Some("ai-8gb"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("axum","Desktop / Backend","Rust","Axum",&["rustc","cargo"],Some("rust"),None,"Planning target only. Check exact framework release requirements before installation or project creation."),
t("actix","Desktop / Backend","Rust","Actix Web",&["rustc","cargo"],Some("rust"),None,"Planning target only. Check exact framework release requirements before installation or project creation."),
t("rocket","Desktop / Backend","Rust","Rocket",&["rustc","cargo"],Some("rust"),None,"Planning target only. Check exact framework release requirements before installation or project creation."),
t("asp-net-core","Backend / Desktop","C#","ASP.NET Core",&["dotnet","dotnet-sdk"],Some("dotnet"),Some("dotnet-windows"),"Planning target only. Check exact framework release requirements before installation or project creation."),
t("gin","Backend","Go","Gin",&["go"],Some("go"),None,"Planning target only. Check exact framework release requirements before installation or project creation."),
t("fiber","Backend","Go","Fiber",&["go"],Some("go"),None,"Planning target only. Check exact framework release requirements before installation or project creation."),
        t(
            "node",
            "Web",
            "JavaScript / TypeScript",
            "Node.js",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Choose npm, pnpm, Yarn or Bun per project.",
        ),
        t(
            "react",
            "Web",
            "JavaScript / TypeScript",
            "React",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Node runtime version, not framework version.",
        ),
        t(
            "vue",
            "Web",
            "JavaScript / TypeScript",
            "Vue.js",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Framework version follows native manager.",
        ),
        t(
            "angular",
            "Web",
            "TypeScript",
            "Angular",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Check Angular/Node/TypeScript version matrix.",
        ),
        t(
            "svelte",
            "Web",
            "JavaScript / TypeScript",
            "Svelte",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Review framework-specific requirements.",
        ),
        t(
            "nest",
            "Backend",
            "TypeScript",
            "NestJS",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Native package manager resolves transitive graph.",
        ),
        t(
            "php",
            "Backend",
            "PHP",
            "Plain PHP",
            &["php", "composer"],
            Some("php"),
            Some("php-83"),
            "PHP extensions vary with framework version; inspect project manifest.",
        ),
        t(
            "python",
            "Backend",
            "Python",
            "Plain Python",
            &["python", "pip"],
            Some("python"),
            Some("python-314"),
            "Use isolated virtual environment; choose pip/uv/Poetry based on project.",
        ),
        t(
            "ai",
            "AI / Data",
            "Python",
            "Python AI environment",
            &["python", "pip"],
            Some("python"),
            Some("ai-8gb"),
            "CUDA framework build, GPU and model-specific requirements need separate validation.",
        ),
        t(
            "java",
            "Backend",
            "Java",
            "Spring Boot (Maven)",
            &["java", "javac", "maven"],
            Some("jdk"),
            None,
            "JDK requirements vary by Spring Boot version; review project.",
        ),
        t(
            "gradle",
            "Mobile / Backend",
            "Java / Kotlin",
            "Gradle / Android",
            &["java", "javac", "gradle", "adb", "sdkmanager"],
            Some("jdk"),
            Some("android-studio"),
            "Use verified wrapper and AGP/JDK compatibility; Android SDK setup later.",
        ),
        t(
            "dotnet",
            "Backend / Desktop",
            "C#",
            ".NET SDK",
            &["dotnet", "dotnet-sdk"],
            Some("dotnet"),
            Some("dotnet-windows"),
            "SDK rollForward, workload and target framework must be reviewed.",
        ),
        t(
            "rust",
            "Desktop / Backend",
            "Rust",
            "Plain Rust",
            &["rustc", "cargo"],
            Some("rust"),
            None,
            "Choose target toolchain and native build dependencies.",
        ),
        t(
            "tauri",
            "Desktop",
            "Rust / TypeScript",
            "Tauri",
            &["rustc", "cargo", "node", "npm", "msvc"],
            Some("rust"),
            Some("tauri-windows"),
            "WebView2 and C++ workload must be verified.",
        ),
        t(
            "electron",
            "Desktop",
            "JavaScript / TypeScript",
            "Electron",
            &["node", "npm"],
            Some("node"),
            Some("node-windows"),
            "Native modules may require toolchain and target architecture.",
        ),
        t(
            "go",
            "Backend",
            "Go",
            "Go / Gin / Fiber",
            &["go"],
            Some("go"),
            Some("go-121-plus"),
            "cgo/toolchain requirements are project-specific.",
        ),
        t(
            "flutter",
            "Mobile / Desktop",
            "Dart",
            "Flutter",
            &["flutter", "dart", "adb"],
            Some("flutter"),
            Some("flutter-windows"),
            "Android and Windows target prerequisites differ.",
        ),
        t(
            "react-native",
            "Mobile",
            "TypeScript",
            "React Native",
            &["node", "npm", "java", "adb"],
            Some("node"),
            Some("android-studio"),
            "Native Android toolchain; native iOS requires macOS.",
        ),
        t(
            "ios",
            "Mobile",
            "Swift",
            "Swift / native iOS",
            &["swift"],
            None,
            Some("xcode"),
            "Native iOS tooling is macOS-restricted.",
        ),
        t(
            "cpp",
            "Native / Embedded",
            "C / C++",
            "CMake / compiler",
            &["cmake", "ninja"],
            None,
            None,
            "Select MSVC/GCC/Clang and target SDK; do not assume all compilers are required.",
        ),
        t(
            "ruby",
            "Backend",
            "Ruby",
            "Ruby on Rails",
            &["ruby", "bundler"],
            None,
            None,
            "Gemfile evaluation requires trust.",
        ),
        t(
            "docker",
            "DevOps",
            "Multi-language",
            "Docker / Compose",
            &["docker"],
            None,
            Some("docker-wsl"),
            "WSL backend requirements and licensing separate.",
        ),
        t(
            "unity",
            "Game",
            "C#",
            "Unity",
            &["unity"],
            None,
            Some("unity-6"),
            "Editor/Hub and license setup manual.",
        ),
        t(
            "unreal",
            "Game",
            "C++",
            "Unreal Engine",
            &["unreal", "msvc"],
            None,
            Some("unreal-5"),
            "Version-specific editor and build requirements.",
        ),
        t(
            "godot",
            "Game",
            "GDScript / C#",
            "Godot",
            &["godot"],
            None,
            Some("godot-editor"),
            "Renderer and optional .NET SDK depend on edition.",
        ),
        t(
            "data-r",
            "AI / Data",
            "R",
            "R",
            &["r"],
            None,
            None,
            "Native package/system library requirements are unverified.",
        ),
        t(
            "zig",
            "Native / Embedded",
            "Zig",
            "Zig",
            &["zig"],
            None,
            None,
            "Target/toolchain support must be verified.",
        ),
        t(
            "scala",
            "Backend",
            "Scala",
            "Scala / sbt",
            &["scala", "sbt", "java"],
            Some("jdk"),
            None,
            "Check Scala/sbt/JDK matrix.",
        ),
        t(
            "elixir",
            "Backend",
            "Elixir",
            "Elixir / Phoenix",
            &["elixir", "mix", "erlang"],
            None,
            None,
            "Check OTP/Elixir compatibility.",
        ),
        t(
            "lua",
            "Native / Embedded",
            "Lua",
            "Lua",
            &["lua"],
            None,
            None,
            "Lua version and native modules vary.",
        ),
        t(
            "perl",
            "Backend",
            "Perl",
            "Perl",
            &["perl"],
            None,
            None,
            "Native module compatibility requires review.",
        ),
    ]
}
pub fn preset_plan(id: &str, version: Option<&str>, inv: &Inventory) -> Option<Plan> {
    let target = targets().into_iter().find(|t| t.id == id)?;
    if version.is_some_and(|v| v.is_empty() || v.len() > 100 || safe_constraint(v) != v) {
        return None;
    }
    let mut out = Plan::default();
    for (i, n) in target.tools.iter().enumerate() {
        let e = match n.as_str() {
            "node" | "npm" => Node,
            "php" | "composer" => Php,
            "python" | "pip" => Python,
            "rustc" | "cargo" => Rust,
            "go" => Go,
            "java" | "javac" => Java,
            "flutter" | "dart" => Dart,
            "dotnet" | "dotnet-sdk" => Dotnet,
            _ => Other,
        };
        let r = Requirement {
            module: "new environment".into(),
            ecosystem: e,
            kind: if i == 0 { Runtime } else { Tool },
            name: n.clone(),
            constraint: if i == 0 && target.provider.is_some() {
                version.unwrap_or("*").into()
            } else {
                "*".into()
            },
            source: "preset".into(),
            conditional: false,
        };
        out.checks.push(candidate_check(&r, inv))
    }
    step(&mut out,"new environment","DevUnison planning","Review hardware, runtime versions, required tools, permissions and disk before creating a project","No project/lockfile created",None,&target.notes);
    Some(out)
}

pub fn apply_framework_requirements(
    plan: &mut Plan,
    target: &Target,
    runtime_version: Option<&str>,
    requirements: &std::collections::BTreeMap<String, String>,
    inv: &Inventory,
) {
    if requirements.is_empty() {
        issue_out(plan,"new environment","framework_metadata_incomplete","review","The selected framework release did not supply runtime requirements. Consult its official documentation.");
        return;
    }
    for (name, raw) in requirements.iter().take(40) {
        let (ecosystem, tool, kind, constraint) = match name.as_str() {
            "node" => (Node, "node", Runtime, raw.clone()),
            "npm" => (Node, "npm", Tool, raw.clone()),
            "php" => (Php, "php", Runtime, raw.clone()),
            "python" => (Python, "python", Runtime, raw.clone()),
            "rust" => (Rust, "rustc", Runtime, format!(">={raw}")),
            "ruby" => (Ruby, "ruby", Runtime, raw.clone()),
            x if x.starts_with("ext-") => (Php, x, Extension, raw.clone()),
            _ => {
                issue_out(
                    plan,
                    "new environment",
                    "framework_platform_review",
                    "review",
                    "A framework-specific platform/API prerequisite needs manual verification.",
                );
                continue;
            }
        };
        if safe_constraint(&constraint) != constraint {
            continue;
        }
        let r = Requirement {
            module: "framework release".into(),
            ecosystem,
            kind,
            name: tool.into(),
            constraint: constraint.clone(),
            source: "published release requirements".into(),
            conditional: false,
        };
        plan.checks.push(candidate_check(&r, inv));
        if target.tools.first().is_some_and(|t| t == tool) {
            if let Some(selected) = runtime_version {
                match version_match(ecosystem,&constraint,selected){
                    Match::Mismatch=>issue_out(plan,"new environment","framework_runtime_conflict","blocker","Selected runtime version conflicts with the selected framework's published requirement."),
                    Match::Unknown=>issue_out(plan,"new environment","framework_runtime_unknown","review","The selected runtime constraint could not be evaluated reliably."),
                    Match::Match=>{}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ecosystem_versions() {
        assert_eq!(
            version_match(Node, "^18.0.0 || >=20.0.0", "20.3.0"),
            Match::Match
        );
        assert_eq!(version_match(Node, "1.2.3", "1.2.4"), Match::Mismatch);
        assert_eq!(
            version_match(Python, ">=3.10,<3.13", "3.12.4"),
            Match::Match
        );
        assert_eq!(version_match(Python, "~=3.10.0", "3.11.1"), Match::Mismatch);
        assert_eq!(version_match(Php, "^8.1 || ^9.0", "8.3.1"), Match::Match);
        assert_eq!(version_match(Php, "~8.1", "8.2.1"), Match::Unknown);
        assert_eq!(version_match(Rust, ">=1.80", "1.79.0"), Match::Mismatch);
    }
    #[test]
    fn never_executable_and_targets_unique() {
        let a = Analysis::default();
        assert!(!plan(&a, &Inventory::default()).executable);
        let ts = targets();
        let ids: BTreeSet<_> = ts.iter().map(|x| &x.id).collect();
        assert_eq!(ts.len(), ids.len());
        assert!(preset_plan("bad", None, &Inventory::default()).is_none());
        assert!(preset_plan("node", Some("https://secret"), &Inventory::default()).is_none());
    }
}
