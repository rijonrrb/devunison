use crate::model::*;
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value as V;
use std::{collections::BTreeMap, fmt};
use Ecosystem::*;
use Kind::*;

// serde_json normally accepts duplicate object keys. Reject ambiguous manifests.
struct Strict(V);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Vis;
        impl<'de> Visitor<'de> for Vis {
            type Value = Strict;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("JSON with unique object keys")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Strict, E> {
                Ok(Strict(V::Bool(v)))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Strict, E> {
                Ok(Strict(V::from(v)))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Strict, E> {
                Ok(Strict(V::from(v)))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Strict, E> {
                Ok(Strict(V::from(v)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Strict, E> {
                Ok(Strict(V::String(v.into())))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Strict, E> {
                Ok(Strict(V::String(v)))
            }
            fn visit_none<E: de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(V::Null))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(V::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut out = Vec::new();
                while let Some(Strict(v)) = a.next_element()? {
                    if out.len() >= 100_000 {
                        return Err(de::Error::custom("array limit"));
                    }
                    out.push(v)
                }
                Ok(Strict(V::Array(out)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some((key, Strict(value))) = a.next_entry::<String, Strict>()? {
                    if out.len() >= 100_000 || out.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate or oversized object"));
                    }
                }
                Ok(Strict(V::Object(out)))
            }
        }
        d.deserialize_any(Vis)
    }
}
pub(crate) fn json(s: &str) -> Result<V, ()> {
    serde_json::from_str::<Strict>(s)
        .map(|x| x.0)
        .map_err(|_| ())
}
fn toml(s: &str) -> Result<V, ()> {
    let t: toml::Value = toml::from_str(s).map_err(|_| ())?;
    serde_json::to_value(t).map_err(|_| ())
}
fn yaml(s: &str) -> Result<V, ()> {
    // Budget applies to parser events and replay. Includes and merges are not permitted.
    let mut options = serde_saphyr::Options::default();
    let mut budget = serde_saphyr::Budget::default();
    budget.max_depth = 48;
    budget.max_documents = 1;
    budget.max_nodes = 200_000;
    budget.max_events = 400_000;
    budget.max_aliases = 256;
    budget.max_anchors = 256;
    budget.max_inclusion_depth = 0;
    budget.max_total_scalar_bytes = 24 * 1024 * 1024;
    options.budget = Some(budget);
    options.merge_keys = serde_saphyr::options::MergeKeyPolicy::Error;
    options.duplicate_keys = serde_saphyr::options::DuplicateKeyPolicy::Error;
    options.with_snippet = false;
    serde_saphyr::from_str_with_options(s, options).map_err(|_| ())
}
fn obj(v: &V) -> impl Iterator<Item = (&String, &V)> {
    v.as_object().into_iter().flat_map(|x| x.iter())
}
fn arr(v: &V) -> impl Iterator<Item = &V> {
    v.as_array().into_iter().flatten()
}
fn strv(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
fn vers(v: &V) -> &str {
    v.as_str()
        .or_else(|| v.get("version").and_then(V::as_str))
        .unwrap_or("(complex reference)")
}
fn dep_names(v: &V) -> Vec<String> {
    obj(v)
        .map(|(k, _)| k.clone())
        .chain(
            arr(v)
                .filter_map(|x| x.as_str().or_else(|| x.get("name").and_then(V::as_str)))
                .map(|x| x.split_whitespace().next().unwrap_or("").to_owned()),
        )
        .take(256)
        .collect()
}
fn framework(a: &mut Analysis, n: &str) {
    let f = match n.to_ascii_lowercase().as_str() {
        "next" => "Next.js",
        "react" => "React",
        "react-native" => "React Native",
        "vue" => "Vue.js",
        "nuxt" => "Nuxt",
        "@angular/core" => "Angular",
        "svelte" => "Svelte",
        "@sveltejs/kit" => "SvelteKit",
        "express" => "Express.js",
        "@nestjs/core" => "NestJS",
        "redux" | "@reduxjs/toolkit" => "Redux",
        "laravel/framework" => "Laravel",
        "symfony/framework-bundle" => "Symfony",
        "codeigniter4/framework" => "CodeIgniter",
        "django" => "Django",
        "flask" => "Flask",
        "fastapi" => "FastAPI",
        "torch" => "PyTorch",
        "tensorflow" => "TensorFlow",
        "keras" => "Keras",
        "tauri" | "@tauri-apps/api" => "Tauri",
        "electron" => "Electron",
        "spring-boot-starter" | "spring-boot-starter-web" => "Spring Boot",
        "github.com/gin-gonic/gin" => "Gin",
        "github.com/gofiber/fiber/v2" | "github.com/gofiber/fiber/v3" => "Fiber",
        "axum" => "Axum",
        "actix-web" => "Actix Web",
        "rocket" => "Rocket",
        "flutter" => "Flutter",
        "rails" => "Ruby on Rails",
        _ => return,
    };
    a.frameworks.push(f.into())
}
#[allow(clippy::too_many_arguments)]
fn req(
    a: &mut Analysis,
    m: &str,
    e: Ecosystem,
    k: Kind,
    n: &str,
    v: &str,
    p: &str,
    conditional: bool,
) {
    add_req(a, m, e, k, n, v, p, conditional);
    if matches!(k, Direct | Dev | Optional | Peer) {
        framework(a, n)
    }
}
fn map_req(a: &mut Analysis, m: &str, e: Ecosystem, k: Kind, v: &V, p: &str, conditional: bool) {
    for (n, r) in obj(v) {
        req(
            a,
            m,
            e,
            k,
            n,
            vers(r),
            p,
            conditional || r.get("optional").and_then(V::as_bool) == Some(true),
        )
    }
}
fn runtime(a: &mut Analysis, m: &str, e: Ecosystem, n: &str, v: &str, p: &str) {
    req(a, m, e, Runtime, n, v, p, false)
}
fn tool(a: &mut Analysis, m: &str, e: Ecosystem, n: &str, v: &str, p: &str) {
    req(a, m, e, Tool, n, v, p, false)
}
#[allow(clippy::too_many_arguments)]
fn row(
    a: &mut Analysis,
    m: &str,
    e: Ecosystem,
    n: &str,
    v: &str,
    p: &str,
    id: usize,
    deps: Vec<String>,
) {
    if n.is_empty() || v.is_empty() {
        return;
    }
    add_locked(
        a,
        Locked {
            module: m.into(),
            ecosystem: e,
            name: n.into(),
            version: v.into(),
            locator: format!("entry-{id}"),
            source: p.into(),
            dependencies: deps,
        },
    )
}
fn node(a: &mut Analysis, m: &str, p: &str, v: &V) {
    runtime(
        a,
        m,
        Node,
        "node",
        v["engines"]["node"].as_str().unwrap_or("*"),
        p,
    );
    let pm = strv(&v["packageManager"]);
    let recognized = pm
        .split_once('@')
        .filter(|(n, _)| matches!(*n, "npm" | "pnpm" | "yarn" | "bun"));
    if let Some((n, ver)) = recognized {
        tool(a, m, Node, n, ver.split('+').next().unwrap_or(ver), p)
    } else if !pm.is_empty() {
        issue(
            a,
            m,
            "manager_pin",
            "review",
            "Unrecognized packageManager pin; no manager assumed.",
        )
    }
    for n in ["npm", "pnpm", "yarn", "bun"] {
        if let Some(r) = v["engines"][n].as_str() {
            tool(a, m, Node, n, r, p)
        }
    }
    for (k, field) in [
        (Direct, "dependencies"),
        (Dev, "devDependencies"),
        (Optional, "optionalDependencies"),
        (Peer, "peerDependencies"),
    ] {
        map_req(a, m, Node, k, &v[field], p, matches!(k, Optional | Peer))
    }
    if let Some(scripts) = v["scripts"].as_object() {
        let names: Vec<_> = ["build", "dev", "start", "test"]
            .into_iter()
            .filter(|n| {
                scripts
                    .get(*n)
                    .and_then(V::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
            })
            .map(str::to_owned)
            .collect();
        if !names.is_empty() {
            a.script_names.insert(m.to_owned(), names);
        }
    }
    if v.get("scripts").is_some() {
        issue(a,m,"lifecycle_scripts","review","Project scripts are present. No scripts were executed; require trust review before installation or running.")
    }
    if v.get("workspaces").is_some() {
        issue(a,m,"workspace","review","Workspace declaration detected; nested manifests scanned within bounds, native manager must resolve workspace membership.")
    }
    if v.get("overrides").is_some() || v.get("resolutions").is_some() {
        issue(a,m,"overrides","review","Overrides/resolutions require the native package manager to determine the final graph.")
    }
}
fn npm_lock(a: &mut Analysis, m: &str, p: &str, v: &V) {
    if let Some(packages) = v["packages"].as_object() {
        for (i, (key, val)) in packages.iter().enumerate() {
            if key.is_empty() {
                continue;
            }
            let name = val["name"]
                .as_str()
                .or_else(|| key.rsplit_once("node_modules/").map(|(_, x)| x))
                .unwrap_or("");
            let mut deps = dep_names(&val["dependencies"]);
            deps.extend(dep_names(&val["optionalDependencies"]));
            deps.extend(dep_names(&val["peerDependencies"]));
            row(a, m, Node, name, strv(&val["version"]), p, i, deps)
        }
        if let Some(root) = packages.get("").filter(|r| r.is_object()) {
            a.lock_roots.push(p.into());
            for (k, f) in [
                (Direct, "dependencies"),
                (Dev, "devDependencies"),
                (Optional, "optionalDependencies"),
                (Peer, "peerDependencies"),
            ] {
                for (n, x) in obj(&root[f]) {
                    req(a, m, Node, k, n, vers(x), p, true)
                }
            }
        }
    } else {
        fn walk(a: &mut Analysis, m: &str, p: &str, v: &V, depth: usize) {
            if depth > 32 {
                a.truncated = true;
                return;
            }
            for (n, x) in obj(v) {
                let i = a.locked.len();
                row(
                    a,
                    m,
                    Node,
                    n,
                    strv(&x["version"]),
                    p,
                    i,
                    dep_names(&x["requires"]),
                );
                walk(a, m, p, &x["dependencies"], depth + 1)
            }
        }
        walk(a, m, p, &v["dependencies"], 0)
    }
}
fn composer(a: &mut Analysis, m: &str, p: &str, v: &V) {
    runtime(
        a,
        m,
        Php,
        "php",
        v["require"]["php"].as_str().unwrap_or("*"),
        p,
    );
    tool(a, m, Php, "composer", "*", p);
    for (k, f) in [(Direct, "require"), (Dev, "require-dev")] {
        for (n, x) in obj(&v[f]) {
            let kind = if n == "php" {
                Runtime
            } else if n.starts_with("ext-") {
                Extension
            } else if n.starts_with("lib-") || n.starts_with("composer-") {
                Tool
            } else {
                k
            };
            req(a, m, Php, kind, n, vers(x), p, k == Dev)
        }
    }
    if v.get("scripts").is_some()
        || v.get("repositories").is_some()
        || v["config"].get("allow-plugins").is_some()
    {
        issue(
            a,
            m,
            "composer_config",
            "review",
            "Composer scripts, repositories or plugin configuration require explicit trust review.",
        )
    }
    if v["config"].get("platform").is_some() {
        issue(
            a,
            m,
            "platform_override",
            "review",
            "Composer platform override is not evidence of installed PHP/extensions.",
        )
    }
}
fn composer_lock(a: &mut Analysis, m: &str, p: &str, v: &V) {
    for f in ["packages", "packages-dev"] {
        for x in arr(&v[f]) {
            let i = a.locked.len();
            row(
                a,
                m,
                Php,
                strv(&x["name"]),
                strv(&x["version"]),
                p,
                i,
                dep_names(&x["require"]),
            );
            for (n, c) in obj(&x["require"]) {
                if n == "php" || n.starts_with("ext-") {
                    req(
                        a,
                        m,
                        Php,
                        if n == "php" { Runtime } else { Extension },
                        n,
                        vers(c),
                        p,
                        true,
                    )
                }
            }
        }
    }
}
fn python_line(a: &mut Analysis, m: &str, p: &str, line: &str, k: Kind, conditional: bool) {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return;
    }
    if line.starts_with('-') || line.contains("://") && line.split_once('@').is_none() {
        issue(
            a,
            m,
            "python_external",
            "review",
            "Requirements option/include or external reference was not followed. Review locally.",
        );
        return;
    }
    let (body, marker) = line
        .split_once(';')
        .map_or((line, false), |(b, _)| (b, true));
    let end = body
        .find(|c: char| !(c.is_ascii_alphanumeric() || "_.-".contains(c)))
        .unwrap_or(body.len());
    let n = &body[..end];
    let mut r = body[end..].trim();
    if r.starts_with('[') {
        if let Some(i) = r.find(']') {
            r = r[i + 1..].trim()
        } else {
            issue(
                a,
                m,
                "python_spec",
                "review",
                "Malformed extras declaration.",
            );
            return;
        }
    }
    if let Some((v, _)) = r.split_once(" --hash") {
        r = v.trim()
    }
    if r.starts_with('@') {
        r = "(complex reference)"
    }
    if n.is_empty() {
        issue(
            a,
            m,
            "python_spec",
            "review",
            "Dependency specifier not recognized.",
        );
        return;
    }
    req(a, m, Python, k, n, r, p, conditional || marker)
}
fn python(a: &mut Analysis, m: &str, p: &str, v: &V) {
    runtime(
        a,
        m,
        Python,
        "python",
        v["project"]["requires-python"]
            .as_str()
            .or_else(|| v["tool"]["poetry"]["dependencies"]["python"].as_str())
            .unwrap_or("*"),
        p,
    );
    for x in arr(&v["project"]["dependencies"]) {
        python_line(a, m, p, strv(x), Direct, false)
    }
    for (_, xs) in obj(&v["project"]["optional-dependencies"]) {
        for x in arr(xs) {
            python_line(a, m, p, strv(x), Optional, true)
        }
    }
    for (_, xs) in obj(&v["dependency-groups"]) {
        for x in arr(xs) {
            if let Some(s) = x.as_str() {
                python_line(a, m, p, s, Dev, true)
            } else {
                issue(
                    a,
                    m,
                    "python_group",
                    "review",
                    "Group include requires native dependency group expansion.",
                )
            }
        }
    }
    for x in arr(&v["build-system"]["requires"]) {
        python_line(a, m, p, strv(x), Build, true)
    }
    for (n, x) in obj(&v["tool"]["poetry"]["dependencies"]) {
        if n != "python" {
            req(
                a,
                m,
                Python,
                Direct,
                n,
                vers(x),
                p,
                x.get("markers").is_some() || x.get("optional").is_some(),
            )
        }
    }
    for (_, g) in obj(&v["tool"]["poetry"]["group"]) {
        map_req(a, m, Python, Dev, &g["dependencies"], p, true)
    }
    if v["project"].get("dynamic").is_some() {
        issue(a,m,"dynamic_metadata","review","Dynamic Python metadata requires build backend evaluation; never executed during inspection.")
    }
    if v.get("tool").and_then(|t| t.get("uv")).is_some() {
        tool(a, m, Python, "uv", "*", p)
    }
    if v["tool"].get("poetry").is_some() {
        tool(a, m, Python, "poetry", "*", p)
    }
}
fn cargo(a: &mut Analysis, m: &str, p: &str, v: &V) {
    let min = v["package"]["rust-version"]
        .as_str()
        .or_else(|| v["workspace"]["package"]["rust-version"].as_str());
    let r = min.map(|s| format!(">={s}")).unwrap_or("*".into());
    runtime(a, m, Rust, "rustc", &r, p);
    tool(a, m, Rust, "cargo", "*", p);
    for (k, f) in [
        (Direct, "dependencies"),
        (Dev, "dev-dependencies"),
        (Build, "build-dependencies"),
    ] {
        map_req(a, m, Rust, k, &v[f], p, k != Direct);
        map_req(a, m, Rust, k, &v["workspace"][f], p, true);
        for (_, t) in obj(&v["target"]) {
            map_req(a, m, Rust, k, &t[f], p, true)
        }
    }
    if v.get("workspace").is_some() {
        issue(a,m,"cargo_workspace","review","Workspace inheritance, feature unification and target cfg need native Cargo resolution.")
    }
    if v.get("patch").is_some() || v.get("replace").is_some() {
        issue(
            a,
            m,
            "cargo_override",
            "review",
            "Cargo patch/replace sources require trust review.",
        )
    }
}
fn go_mod(a: &mut Analysis, m: &str, p: &str, s: &str) {
    runtime(a, m, Go, "go", "*", p);
    let mut require = false;
    for line in s.lines().take(100_000) {
        let t = line.trim();
        let indirect = t.ends_with("// indirect");
        let t = t.split("//").next().unwrap_or("").trim();
        if t == "require (" {
            require = true;
            continue;
        }
        if t == ")" {
            require = false;
            continue;
        }
        let mut words = t.split_whitespace();
        let Some(first) = words.next() else { continue };
        if first == "go" {
            if let Some(v) = words.next() {
                runtime(a, m, Go, "go", &format!(">={v}"), p)
            }
        } else if first == "toolchain" {
            if let Some(v) = words.next() {
                req(a, m, Go, Runtime, "go", v.trim_start_matches("go"), p, true)
            }
        } else if first == "require" || require {
            let n = if require { Some(first) } else { words.next() };
            if let (Some(n), Some(v)) = (n, words.next()) {
                req(
                    a,
                    m,
                    Go,
                    if indirect { Indirect } else { Direct },
                    n,
                    v,
                    p,
                    indirect,
                )
            }
        } else if matches!(first, "replace" | "exclude" | "retract" | "tool") {
            issue(
                a,
                m,
                "go_directive",
                "review",
                "Go module replacement/exclusion/tool directives require native Go resolution.",
            )
        }
    }
}
fn dart(a: &mut Analysis, m: &str, p: &str, v: &V) {
    runtime(
        a,
        m,
        Dart,
        "dart",
        v["environment"]["sdk"].as_str().unwrap_or("*"),
        p,
    );
    if v["dependencies"].get("flutter").is_some() || v["environment"].get("flutter").is_some() {
        runtime(
            a,
            m,
            Dart,
            "flutter",
            v["environment"]["flutter"].as_str().unwrap_or("*"),
            p,
        );
        framework(a, "flutter")
    }
    for (k, f) in [(Direct, "dependencies"), (Dev, "dev_dependencies")] {
        map_req(a, m, Dart, k, &v[f], p, k == Dev)
    }
    if v.get("dependency_overrides").is_some() {
        issue(
            a,
            m,
            "dart_overrides",
            "review",
            "Dependency overrides must be resolved by pub.",
        )
    }
}
fn pnpm(a: &mut Analysis, m: &str, p: &str, v: &V) {
    let packages = &v["packages"];
    let snapshots = &v["snapshots"];
    for (i, (key, x)) in obj(packages).enumerate() {
        let base = key.trim_start_matches('/').split('(').next().unwrap_or("");
        let Some((n, ver)) = base.rsplit_once('@') else {
            continue;
        };
        let mut ds = dep_names(&x["dependencies"]);
        ds.extend(dep_names(&snapshots[key]["dependencies"]));
        ds.extend(dep_names(&snapshots[key]["optionalDependencies"]));
        row(a, m, Node, n, ver, p, i, ds)
    }
    if packages.as_object().is_none() {
        issue(
            a,
            m,
            "pnpm_format",
            "review",
            "Lockfile version has no recognized packages map.",
        )
    }
    if v.get("importers").is_some() {
        issue(a,m,"pnpm_workspace","review","pnpm importers/peer snapshots require native resolution; locked rows are an inventory, not a complete resolved graph.")
    }
}
fn yarn(a: &mut Analysis, m: &str, p: &str, s: &str) -> bool {
    if s.contains("__metadata:") {
        let Ok(v) = yaml(s) else { return false };
        for (i, (key, x)) in obj(&v).enumerate() {
            if key == "__metadata" {
                continue;
            }
            let k = key.split(", ").next().unwrap_or(key);
            let Some((name, _)) = k
                .trim_start_matches('"')
                .split_once("@npm:")
                .or_else(|| k.rsplit_once('@'))
            else {
                continue;
            };
            row(
                a,
                m,
                Node,
                name,
                strv(&x["version"]),
                p,
                i,
                dep_names(&x["dependencies"]),
            )
        }
        return true;
    }
    if !s.contains("yarn lockfile v1") {
        return false;
    }
    let mut name = String::new();
    let mut version = String::new();
    let mut deps = Vec::new();
    let mut in_deps = false;
    for line in s.lines().take(200_000) {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            let i = a.locked.len();
            row(a, m, Node, &name, &version, p, i, std::mem::take(&mut deps));
            version.clear();
            in_deps = false;
            let key = t
                .trim_matches('"')
                .split(", ")
                .next()
                .unwrap_or("")
                .trim_matches('"');
            name = key
                .rfind('@')
                .map(|i| key[..i].to_owned())
                .unwrap_or_default();
        } else if let Some(v) = t.strip_prefix("version ") {
            version = v.trim_matches('"').into()
        } else if t == "dependencies:" || t == "optionalDependencies:" {
            in_deps = true
        } else if line.starts_with("    ") && in_deps {
            if let Some(n) = t.split_whitespace().next() {
                deps.push(n.trim_matches('"').to_owned())
            }
        } else if line.starts_with("  ") && !line.starts_with("    ") {
            in_deps = false
        }
    }
    let i = a.locked.len();
    row(a, m, Node, &name, &version, p, i, deps);
    true
}
fn toml_lock(a: &mut Analysis, m: &str, p: &str, e: Ecosystem, v: &V) {
    for (i, x) in arr(&v["package"]).enumerate() {
        row(
            a,
            m,
            e,
            strv(&x["name"]),
            strv(&x["version"]),
            p,
            i,
            dep_names(&x["dependencies"]),
        )
    }
}
fn yaml_pub_lock(a: &mut Analysis, m: &str, p: &str, v: &V) {
    for (i, (n, x)) in obj(&v["packages"]).enumerate() {
        row(a, m, Dart, n, strv(&x["version"]), p, i, Vec::new())
    }
}
fn pin(a: &mut Analysis, m: &str, p: &str, s: &str, e: Ecosystem, n: &str) {
    if let Some(v) = s
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
    {
        runtime(a, m, e, n, v, p)
    }
}

#[derive(Default)]
struct XmlNode {
    name: String,
    text: String,
    attrs: BTreeMap<String, String>,
    conditional: bool,
    children: BTreeMap<String, String>,
}
fn xml(a: &mut Analysis, m: &str, p: &str, s: &str, maven: bool) -> bool {
    use quick_xml::{events::Event, Reader};
    let mut reader = Reader::from_str(s);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut seen = 0usize;
    if maven {
        runtime(a, m, Java, "java", "*", p);
        tool(a, m, Java, "maven", "*", p)
    } else {
        runtime(a, m, Dotnet, "dotnet", "*", p)
    }
    let close = |a: &mut Analysis, stack: &mut Vec<XmlNode>| -> Result<(), ()> {
        let x = stack.pop().ok_or(())?;
        let parent = stack.last().map(|x| x.name.as_str()).unwrap_or("");
        if maven && x.name == "dependency" && parent == "dependencies" {
            let g = x.children.get("groupId").map(String::as_str).unwrap_or("");
            let n = x
                .children
                .get("artifactId")
                .map(String::as_str)
                .unwrap_or("");
            let name = format!("{g}:{n}");
            let version = x
                .children
                .get("version")
                .map(String::as_str)
                .unwrap_or("(managed version)");
            if !g.is_empty() && !n.is_empty() {
                let scope = x.children.get("scope").map(String::as_str).unwrap_or("");
                let conditional = x.conditional
                    || stack.iter().any(|x| {
                        matches!(
                            x.name.as_str(),
                            "dependencyManagement" | "profiles" | "profile" | "plugin"
                        )
                    });
                req(
                    a,
                    m,
                    Java,
                    if scope == "test" { Dev } else { Direct },
                    &name,
                    version,
                    p,
                    conditional,
                );
                framework(a, n)
            }
        }
        if !maven && matches!(x.name.as_str(), "PackageReference" | "PackageVersion") {
            let n = x.attrs.get("Include").or_else(|| x.attrs.get("Update"));
            let v = x
                .attrs
                .get("Version")
                .or_else(|| x.children.get("Version"))
                .map(String::as_str)
                .unwrap_or("(managed version)");
            if let Some(n) = n {
                req(
                    a,
                    m,
                    Dotnet,
                    Direct,
                    n,
                    v,
                    p,
                    x.conditional || x.name == "PackageVersion" || x.attrs.contains_key("Update"),
                )
            }
        }
        if maven
            && matches!(
                x.name.as_str(),
                "maven.compiler.release" | "maven.compiler.target" | "java.version"
            )
            && parent == "properties"
        {
            runtime(a, m, Java, "java", &format!(">={}", x.text), p)
        }
        if !maven
            && matches!(x.name.as_str(), "TargetFramework" | "TargetFrameworks")
            && parent == "PropertyGroup"
        {
            for v in x.text.split(';') {
                req(a, m, Dotnet, Tool, "target-framework", v, p, true)
            }
        }
        if let Some(parent) = stack.last_mut() {
            if x.text.len() <= 180 && parent.children.len() < 64 {
                parent.children.insert(x.name, x.text);
            }
        }
        Ok(())
    };
    loop {
        let event = match reader.read_event() {
            Ok(x) => x,
            Err(_) => return false,
        };
        seen += 1;
        if seen > 300_000 || stack.len() > 48 {
            return false;
        }
        let is_empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name().as_ref().to_owned();
                let mut x = XmlNode {
                    name,
                    conditional: stack.last().is_some_and(|x| x.conditional),
                    ..Default::default()
                };
                for attr in e.attributes() {
                    let Ok(attr) = attr else { return false };
                    let key = attr.key.as_ref();
                    if key == "Condition" {
                        x.conditional = true
                    }
                    if matches!(key, "Include" | "Update" | "Version") {
                        let v = attr.value;
                        if v.len() <= 180 {
                            x.attrs.insert(key.to_owned(), v.into_owned());
                        }
                    }
                }
                stack.push(x);
                if is_empty && close(a, &mut stack).is_err() {
                    return false;
                }
            }
            Event::End(_) => {
                if close(a, &mut stack).is_err() {
                    return false;
                }
            }
            Event::Text(t) => {
                if let Some(x) = stack.last_mut() {
                    let raw = t.as_ref();
                    if x.text.len() + raw.len() <= 180 {
                        x.text.push_str(raw);
                    }
                }
            }
            Event::DocType(_) | Event::GeneralRef(_) | Event::PI(_) => return false,
            Event::Eof => return stack.is_empty(),
            _ => {}
        }
    }
}
pub(crate) fn parse(a: &mut Analysis, m: &str, name: &str, p: &str, s: &str) -> &'static str {
    let before = (
        a.requirements.len(),
        a.locked.len(),
        a.frameworks.len(),
        a.issues.len(),
        a.lock_roots.len(),
        a.edge_budget_used,
    );
    let malformed = |a: &mut Analysis| {
        a.requirements.truncate(before.0);
        a.locked.truncate(before.1);
        a.frameworks.truncate(before.2);
        a.issues.truncate(before.3);
        a.lock_roots.truncate(before.4);
        a.edge_budget_used = before.5;
        issue(a,m,"malformed_manifest","error","Manifest or lockfile was malformed or exceeded parser limits. No partial result trusted.");
        "malformed"
    };
    let parsed = match name {
        "package.json"
        | "package-lock.json"
        | "npm-shrinkwrap.json"
        | "composer.json"
        | "composer.lock"
        | "global.json"
        | "packages.lock.json"
        | "vcpkg.json"
        | "Pipfile.lock" => {
            let Ok(v) = json(s) else { return malformed(a) };
            if !v.is_object() {
                return malformed(a);
            }
            match name {
                "package.json" => {
                    if [
                        "dependencies",
                        "devDependencies",
                        "optionalDependencies",
                        "peerDependencies",
                        "engines",
                    ]
                    .iter()
                    .any(|k| v.get(*k).is_some_and(|x| !x.is_object()))
                    {
                        return malformed(a);
                    }
                    node(a, m, p, &v)
                }
                "package-lock.json" | "npm-shrinkwrap.json" => {
                    if v["packages"].as_object().is_none()
                        && v["dependencies"].as_object().is_none()
                    {
                        return malformed(a);
                    }
                    npm_lock(a, m, p, &v)
                }
                "composer.json" => composer(a, m, p, &v),
                "composer.lock" => {
                    if v["packages"].as_array().is_none() {
                        return malformed(a);
                    }
                    composer_lock(a, m, p, &v)
                }
                "global.json" => {
                    runtime(
                        a,
                        m,
                        Dotnet,
                        "dotnet",
                        v["sdk"]["version"].as_str().unwrap_or("*"),
                        p,
                    );
                    issue(
                        a,
                        m,
                        "dotnet_roll_forward",
                        "review",
                        "SDK pin and rollForward policy require native SDK selection.",
                    )
                }
                "packages.lock.json" => {
                    for (_, tfm) in obj(&v["dependencies"]) {
                        for (n, x) in obj(tfm) {
                            let i = a.locked.len();
                            row(
                                a,
                                m,
                                Dotnet,
                                n,
                                strv(&x["resolved"]),
                                p,
                                i,
                                dep_names(&x["dependencies"]),
                            )
                        }
                    }
                }
                "vcpkg.json" => {
                    tool(a, m, Native, "vcpkg", "*", p);
                    for x in arr(&v["dependencies"]) {
                        let n = x.as_str().or_else(|| x["name"].as_str()).unwrap_or("");
                        req(
                            a,
                            m,
                            Native,
                            Direct,
                            n,
                            x["version>="].as_str().unwrap_or("*"),
                            p,
                            x.get("platform").is_some(),
                        )
                    }
                }
                "Pipfile.lock" => {
                    for f in ["default", "develop"] {
                        for (n, x) in obj(&v[f]) {
                            let i = a.locked.len();
                            row(a, m, Python, n, strv(&x["version"]), p, i, Vec::new())
                        }
                    }
                }
                _ => {}
            }
            true
        }
        "pyproject.toml"
        | "uv.lock"
        | "poetry.lock"
        | "Cargo.toml"
        | "Cargo.lock"
        | "rust-toolchain.toml"
        | "Pipfile"
        | "mise.toml"
        | "libs.versions.toml" => {
            let Ok(v) = toml(s) else { return malformed(a) };
            match name {
                "pyproject.toml" => python(a, m, p, &v),
                "uv.lock" | "poetry.lock" => toml_lock(a, m, p, Python, &v),
                "Cargo.toml" => cargo(a, m, p, &v),
                "Cargo.lock" => toml_lock(a, m, p, Rust, &v),
                "rust-toolchain.toml" => {
                    runtime(a, m, Rust, "rustc", strv(&v["toolchain"]["channel"]), p)
                }
                "Pipfile" => {
                    runtime(
                        a,
                        m,
                        Python,
                        "python",
                        v["requires"]["python_version"].as_str().unwrap_or("*"),
                        p,
                    );
                    tool(a, m, Python, "pipenv", "*", p);
                    map_req(a, m, Python, Direct, &v["packages"], p, false);
                    map_req(a, m, Python, Dev, &v["dev-packages"], p, true)
                }
                "libs.versions.toml" => super::extra_formats::gradle_catalog(a, m, p, &v),
                "mise.toml" => {
                    issue(
                        a,
                        m,
                        "mise",
                        "review",
                        "mise tool configuration detected; plugins/tasks not executed.",
                    );
                    for (n, x) in obj(&v["tools"]) {
                        req(a, m, Other, Tool, n, vers(x), p, true)
                    }
                }
                _ => {}
            }
            true
        }
        "pnpm-lock.yaml"
        | "pnpm-workspace.yaml"
        | "pubspec.yaml"
        | "pubspec.lock"
        | "compose.yaml"
        | "compose.yml"
        | "docker-compose.yaml"
        | "docker-compose.yml"
        | "environment.yml"
        | "environment.yaml" => {
            let Ok(v) = yaml(s) else { return malformed(a) };
            if !v.is_object() {
                return malformed(a);
            }
            match name{"pnpm-lock.yaml"=>pnpm(a,m,p,&v),"pnpm-workspace.yaml"=>issue(a,m,"workspace","review","pnpm workspace detected; glob/importer membership must be confirmed by native manager."),"pubspec.yaml"=>dart(a,m,p,&v),"pubspec.lock"=>yaml_pub_lock(a,m,p,&v),
    "environment.yml"|"environment.yaml"=>{tool(a,m,Python,"conda","*",p);for x in arr(&v["dependencies"]){if let Some(s)=x.as_str(){python_line(a,m,p,s,Direct,true)}else{for y in arr(&x["pip"]){python_line(a,m,p,strv(y),Direct,true)}}}},
    _=>{tool(a,m,Container,"docker","*",p);for(n,x)in obj(&v["services"]){req(a,m,Container,Direct,n,"(service image; review locally)",p,true);if x.get("build").is_some(){issue(a,m,"container_build","review","Compose build declaration detected; no Dockerfile/build executed.")}}}
   }
            true
        }
        "pom.xml" => xml(a, m, p, s, true),
        n if n.ends_with(".csproj")
            || n.ends_with(".fsproj")
            || n.ends_with(".vbproj")
            || matches!(n, "Directory.Build.props" | "Directory.Packages.props") =>
        {
            xml(a, m, p, s, false)
        }
        "requirements.txt" | "requirements-dev.txt" => {
            runtime(a, m, Python, "python", "*", p);
            for line in s.lines().take(100_000) {
                python_line(
                    a,
                    m,
                    p,
                    line,
                    if name == "requirements-dev.txt" {
                        Dev
                    } else {
                        Direct
                    },
                    name == "requirements-dev.txt",
                )
            }
            true
        }
        "go.mod" | "go.work" => {
            go_mod(a, m, p, s);
            true
        }
        "go.sum" => {
            issue(
                a,
                m,
                "go_sum",
                "info",
                "go.sum is integrity evidence, not the selected dependency graph.",
            );
            return "recognized_partial";
        }
        "yarn.lock" => yarn(a, m, p, s),
        ".nvmrc" | ".node-version" => {
            pin(a, m, p, s, Node, "node");
            true
        }
        ".python-version" => {
            pin(a, m, p, s, Python, "python");
            true
        }
        ".ruby-version" => {
            pin(a, m, p, s, Ruby, "ruby");
            true
        }
        "rust-toolchain" => {
            pin(a, m, p, s, Rust, "rustc");
            true
        }
        ".tool-versions" => {
            for line in s.lines().take(1000) {
                let mut x = line.split_whitespace();
                if let (Some(n), Some(v)) = (x.next(), x.next()) {
                    let (e, t) = match n {
                        "nodejs" => (Node, "node"),
                        "python" => (Python, "python"),
                        "ruby" => (Ruby, "ruby"),
                        "golang" => (Go, "go"),
                        "java" => (Java, "java"),
                        "php" => (Php, "php"),
                        "rust" => (Rust, "rustc"),
                        _ => (Other, n),
                    };
                    req(a, m, e, Runtime, t, v, p, true)
                }
            }
            true
        }
        "build.gradle"
        | "build.gradle.kts"
        | "settings.gradle"
        | "settings.gradle.kts"
        | "gradle-wrapper.properties" => {
            if name == "gradle-wrapper.properties" {
                super::extra_formats::gradle_wrapper(a, m, p, s)
            } else {
                super::extra_formats::gradle_static(a, m, p, s)
            }
            runtime(a, m, Java, "java", "*", p);
            tool(a, m, Java, "gradle", "*", p);
            issue(a,m,"dynamic_gradle","review","Gradle is executable DSL. Wrapper/build scripts were not executed; native model resolution requires trust.");
            return "recognized_partial";
        }
        "gradle.lockfile" => super::extra_formats::gradle_lock(a, m, p, s),
        "Gemfile.lock" => super::extra_formats::gem_lock(a, m, p, s),
        "Gemfile" => {
            runtime(a, m, Ruby, "ruby", "*", p);
            tool(a, m, Ruby, "bundler", "*", p);
            issue(
                a,
                m,
                "dynamic_ruby",
                "review",
                "Ruby Gemfile is executable; native Bundler resolution required.",
            );
            return "recognized_partial";
        }
        "CMakeLists.txt" | "conanfile.txt" | "conanfile.py" => {
            tool(
                a,
                m,
                Native,
                if name.starts_with("conan") {
                    "conan"
                } else {
                    "cmake"
                },
                "*",
                p,
            );
            issue(a,m,"native_build","review","Native build configuration may execute code; compiler, generator and dependency model not evaluated.");
            return "recognized_partial";
        }
        "Dockerfile" => {
            tool(a, m, Container, "docker", "*", p);
            issue(
                a,
                m,
                "dockerfile",
                "review",
                "Dockerfile found; FROM/build stages and commands require review, never executed.",
            );
            return "recognized_partial";
        }
        "Package.swift" | "Package.resolved" => {
            tool(a, m, Other, "swift", "*", p);
            issue(
                a,
                m,
                "swift_project",
                "review",
                "Swift package manifest/lock detected; native Apple tooling deferred.",
            );
            return "recognized_partial";
        }
        "bun.lock" => super::extra_formats::bun_lock(a, m, p, s),
        "bun.lockb" => {
            tool(a, m, Node, "bun", "*", p);
            issue(
                a,
                m,
                "bun_lock",
                "review",
                "Bun binary lock recognized; not decoded.",
            );
            return "recognized_partial";
        }
        _ => return "recognized_partial",
    };
    if parsed {
        "parsed"
    } else {
        malformed(a)
    }
}
