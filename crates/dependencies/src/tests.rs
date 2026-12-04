use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
static ID: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "devunison-deps-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn write(&self, name: &str, value: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value).unwrap()
    }
    fn scan(&self) -> Analysis {
        analyze(&self.0).expect("fixture scan")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn req(a: &Analysis, n: &str, k: Kind) -> bool {
    a.requirements.iter().any(|r| r.name == n && r.kind == k)
}
#[test]
fn node_workspace_and_lock_conflict() {
    let f = Fixture::new();
    f.write("package.json",r#"{"name":"app","engines":{"node":">=20 <23"},"packageManager":"npm@10.9.0","dependencies":{"react":"^19.0.0"},"devDependencies":{"vite":"^6.0.0"},"scripts":{"postinstall":"never-run"},"workspaces":["apps/*"]}"#);
    f.write("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"}},"node_modules/react":{"version":"18.3.0","dependencies":{"loose-envify":"^1.0.0"}},"node_modules/loose-envify":{"version":"1.4.0"}}}"#);
    f.write(
        "apps/web/package.json",
        r#"{"dependencies":{"next":"^15.0.0"}}"#,
    );
    f.write(
        "node_modules/evil/package.json",
        r#"{"dependencies":{"should-not-scan":"*"}} "#,
    );
    let a = f.scan();
    assert!(req(&a, "node", Kind::Runtime));
    assert!(req(&a, "vite", Kind::Dev));
    assert!(a.frameworks.contains(&"React".into()));
    assert!(a.frameworks.contains(&"Next.js".into()));
    assert!(!req(&a, "should-not-scan", Kind::Direct));
    assert_eq!(a.locked.len(), 2);
    assert!(a
        .locked
        .iter()
        .any(|r| r.dependencies.contains(&"loose-envify".into())));
    let p = plan(&a, &Inventory::default());
    assert!(!p.executable);
    assert!(p.issues.iter().any(|i| i.code == "manifest_lock_delta"));
    assert!(p
        .steps
        .iter()
        .any(|x| x.preview.as_deref() == Some("npm ci --ignore-scripts")));
    assert!(!f.0.join("node_modules/never-run").exists());
}
#[test]
fn php_platform_and_secrets_redacted() {
    let f = Fixture::new();
    f.write("composer.json",r#"{"require":{"php":"^8.2","ext-mbstring":"*","laravel/framework":"^12.0","example/private":"https://user:PRIVATE_TOKEN@example.com/pkg"},"config":{"platform":{"php":"8.2.0"}},"scripts":{"post-install-cmd":"evil"}}"#);
    f.write("composer.lock",r#"{"packages":[{"name":"laravel/framework","version":"v12.2.0","require":{"php":"^8.2","ext-openssl":"*","symfony/console":"^7.0"}},{"name":"symfony/console","version":"v7.3.0"}]}"#);
    f.write(".env", "PRIVATE_TOKEN=SHOULD_NOT_READ");
    let a = f.scan();
    assert!(req(&a, "ext-mbstring", Kind::Extension));
    assert!(req(&a, "ext-openssl", Kind::Extension));
    assert_eq!(a.locked.len(), 2);
    assert!(a.issues.iter().any(|i| i.code == "platform_override"));
    let raw = serde_json::to_string(&a).unwrap();
    assert!(!raw.contains("PRIVATE_TOKEN"));
    assert!(!raw.contains("SHOULD_NOT_READ"));
    assert!(!a.files.iter().any(|f| f.path == ".env"));
    let p = plan(&a, &Inventory::default());
    assert!(p
        .checks
        .iter()
        .any(|c| c.tool == "ext-mbstring" && c.status == "unverified"));
}
#[test]
fn python_groups_markers_lock_and_external_refs() {
    let f = Fixture::new();
    f.write("pyproject.toml",r#"[project]
name = "example"
requires-python = ">=3.10,<3.13"
dependencies = ["Django>=5.1", "uvicorn[standard]>=0.30; sys_platform == 'win32'","private @ https://user:SECRET@example.com/pkg"]
[project.optional-dependencies]
test=["pytest>=8"]
[build-system]
requires=["setuptools>=65"]
[dependency-groups]
dev=["ruff>=0.8"]
"#);
    f.write(
        "uv.lock",
        r#"version=1
[[package]]
name="django"
version="5.2.0"
dependencies=[{name="asgiref"}]
[[package]]
name="asgiref"
version="3.8.1"
"#,
    );
    f.write("requirements.txt","-r ../../outside.txt\n--index-url https://user:SECRET@example.com/simple\nrequests==2.32.4\n");
    let a = f.scan();
    assert!(req(&a, "pytest", Kind::Optional));
    assert!(req(&a, "ruff", Kind::Dev));
    assert!(req(&a, "setuptools", Kind::Build));
    assert!(a
        .requirements
        .iter()
        .any(|x| x.name == "uvicorn" && x.conditional));
    assert!(!serde_json::to_string(&a).unwrap().contains("SECRET"));
    assert_eq!(a.locked.len(), 2);
    assert!(plan(&a, &Inventory::default())
        .steps
        .iter()
        .any(|x| x.manager == "uv"))
}
#[test]
fn rust_go_dart_and_dotnet() {
    let f = Fixture::new();
    f.write("rust/Cargo.toml","[package]\nname='demo'\nversion='0.1.0'\nrust-version='1.80'\n[dependencies]\nserde='1'\n[target.'cfg(windows)'.dependencies]\nwindows='0.62'\n");
    f.write(
        "rust/Cargo.lock",
        "version=4\n[[package]]\nname='serde'\nversion='1.0.229'\n",
    );
    f.write("go/go.mod","module example.com/app\ngo 1.23.0\nrequire (\n github.com/gin-gonic/gin v1.10.0\n golang.org/x/net v0.35.0 // indirect\n)\n");
    f.write("dart/pubspec.yaml","name: demo\nenvironment:\n  sdk: '>=3.4.0 <4.0.0'\ndependencies:\n  flutter:\n    sdk: flutter\n  http: ^1.2.0\n");
    f.write(
        "dart/pubspec.lock",
        "packages:\n  http:\n    version: '1.2.0'\n",
    );
    f.write("dotnet/app.csproj",r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net9.0</TargetFramework></PropertyGroup><ItemGroup><PackageReference Include="Newtonsoft.Json" Version="13.0.3" /></ItemGroup></Project>"#);
    let a = f.scan();
    assert!(req(&a, "rustc", Kind::Runtime));
    assert!(a
        .requirements
        .iter()
        .any(|r| r.name == "windows" && r.conditional));
    assert!(req(&a, "github.com/gin-gonic/gin", Kind::Direct));
    assert!(req(&a, "golang.org/x/net", Kind::Indirect));
    assert!(req(&a, "flutter", Kind::Runtime));
    assert!(req(&a, "Newtonsoft.Json", Kind::Direct));
    assert_eq!(a.locked.len(), 2);
    assert!(
        !a.files.iter().any(|x| x.status == "malformed"),
        "{:?}",
        a.files
    );
}
#[test]
fn maven_static_gradle_partial_and_pnpm() {
    let f = Fixture::new();
    f.write("mvn/pom.xml",r#"<project><properties><java.version>21</java.version></properties><dependencies><dependency><groupId>org.springframework.boot</groupId><artifactId>spring-boot-starter-web</artifactId><version>3.5.0</version></dependency></dependencies></project>"#);
    f.write(
        "gradle/build.gradle.kts",
        "throw RuntimeException(\"do not execute\")",
    );
    f.write(
        "web/package.json",
        r#"{"packageManager":"pnpm@10.0.0","dependencies":{"foo":"^1.0.0"}}"#,
    );
    f.write("web/pnpm-lock.yaml","lockfileVersion: '9.0'\npackages:\n  foo@1.0.0:\n    resolution: {integrity: sha512-test}\nsnapshots:\n  foo@1.0.0:\n    dependencies:\n      bar: 2.0.0\n");
    let a = f.scan();
    assert!(a.frameworks.contains(&"Spring Boot".into()));
    assert!(req(
        &a,
        "org.springframework.boot:spring-boot-starter-web",
        Kind::Direct
    ));
    assert!(a
        .files
        .iter()
        .any(|f| f.path == "gradle/build.gradle.kts" && f.status == "recognized_partial"));
    assert!(a
        .locked
        .iter()
        .any(|r| r.name == "foo" && r.dependencies.contains(&"bar".into())));
}
#[test]
fn malformed_duplicate_and_xml_dtd_fail_closed() {
    let f = Fixture::new();
    f.write(
        "package.json",
        r#"{"dependencies":{"one":"1"},"dependencies":{"evil":"2"}}"#,
    );
    f.write(
        "pom.xml",
        "<!DOCTYPE project [<!ENTITY x SYSTEM 'file:///not-allowed'>]><project>&x;</project>",
    );
    f.write("pubspec.yaml", "name: test\nname: duplicate\n");
    f.write("composer.json", "{invalid");
    let a = f.scan();
    assert_eq!(
        a.files.iter().filter(|f| f.status == "malformed").count(),
        4
    );
    assert!(a.requirements.is_empty());
    assert!(a.locked.is_empty());
    assert!(!plan(&a, &Inventory::default()).executable);
}
#[test]
fn missing_lock_and_manager_conflict() {
    let f = Fixture::new();
    f.write(
        "package.json",
        r#"{"packageManager":"npm@10.0.0","dependencies":{"react":"*"}} "#,
    );
    f.write(
        "yarn.lock",
        "# yarn lockfile v1\nfoo@^1:\n  version \"1.0.0\"\n",
    );
    f.write(
        "package-lock.json",
        r#"{"lockfileVersion":3,"packages":{}}"#,
    );
    let a = f.scan();
    let p = plan(&a, &Inventory::default());
    assert!(p.issues.iter().any(|x| x.code == "manager_conflict"));
    assert!(p.steps.is_empty());
}
#[test]
fn relative_and_drive_root_are_rejected() {
    assert!(analyze(Path::new(".")).is_err());
    let f = Fixture::new();
    let root = f.0.ancestors().last().unwrap();
    assert!(analyze(root).is_err());
}
#[test]
fn scan_does_not_modify_files() {
    let f = Fixture::new();
    let original = r#"{"dependencies":{"react":"^19.0.0"},"scripts":{"install":"bad"}}"#;
    f.write("package.json", original);
    let a = f.scan();
    assert!(a.files[0].sha256.is_some());
    assert_eq!(
        fs::read_to_string(f.0.join("package.json")).unwrap(),
        original
    );
    assert_eq!(fs::read_dir(&f.0).unwrap().count(), 1);
}

#[test]
fn expanded_lock_formats_and_runtime_pin_conflict() {
    let f = Fixture::new();
    f.write("app/package.json",r#"{"packageManager":"bun@1.3.0","engines":{"node":">=20 <23"},"dependencies":{"react":"^19.0.0"}}"#);
    f.write("app/.nvmrc", "18.20.8");
    f.write(
        "app/bun.lock",
        r#"{
 // preserved URLs never displayed
 "lockfileVersion": 1,
 "packages": {
 "react": ["react@19.0.0", "", {"dependencies":{"foo":"1.0.0"}}, "sha512-test",],
 "foo": ["foo@1.0.0", "https://user:SECRET@example.com", {}, "sha512-test"],
 },
 }"#,
    );
    f.write("java/build.gradle.kts","dependencies {\n implementation(\"org.example:demo:1.2.3\")\n testImplementation(\"org.example:test:2.0.0\")\n}\n");
    f.write(
        "java/gradle.lockfile",
        "org.example:demo:1.2.3=runtimeClasspath\n",
    );
    f.write("java/gradle/libs.versions.toml","[versions]\nlib='1.2.3'\n[libraries]\nexample={module='org.example:demo',version.ref='lib'}\n");
    f.write(
        "java/gradle/wrapper/gradle-wrapper.properties",
        "distributionUrl=https\\://services.gradle.org/distributions/gradle-8.14-bin.zip\n",
    );
    f.write(
        "ruby/Gemfile",
        "source 'https://rubygems.org'\ngem 'rails'\n",
    );
    f.write("ruby/Gemfile.lock","GEM\n  remote: https://rubygems.org/\n  specs:\n    rails (8.0.2)\n      rack (>= 3)\n    rack (3.1.0)\n\nDEPENDENCIES\n  rails\n\nBUNDLED WITH\n   2.6.8\n");
    f.write("dotnet/Directory.Packages.props",r#"<Project><ItemGroup><PackageVersion Include="Example.Package" Version="2.1.0"/></ItemGroup></Project>"#);
    let a = f.scan();
    assert!(a
        .locked
        .iter()
        .any(|r| r.name == "react" && r.dependencies.contains(&"foo".into())));
    assert!(a
        .locked
        .iter()
        .any(|r| r.name == "rails" && r.dependencies.contains(&"rack".into())));
    assert!(a.locked.iter().any(|r| r.name == "org.example:demo"));
    assert!(req(&a, "Example.Package", Kind::Direct));
    assert!(a
        .requirements
        .iter()
        .any(|r| r.name == "gradle" && r.constraint == "8.14"));
    assert!(!serde_json::to_string(&a).unwrap().contains("SECRET"));
    assert!(plan(&a, &Inventory::default())
        .issues
        .iter()
        .any(|r| r.code == "runtime_pin_conflict"));
}
#[test]
fn ambiguous_lock_edges_never_invent_target() {
    let f = Fixture::new();
    f.write("package-lock.json",r#"{"packages":{"":{},"node_modules/a":{"version":"1.0.0","dependencies":{"b":"*"}},"node_modules/b":{"version":"1.0.0"},"node_modules/a/node_modules/b":{"version":"2.0.0"}}}"#);
    let a = f.scan();
    assert!(a
        .edges
        .iter()
        .any(|r| r.dependency == "b" && r.status == "ambiguous" && r.candidate.is_none()));
}
#[test]
fn root_lock_missing_dependency_and_wrong_shape() {
    let f = Fixture::new();
    f.write("package.json", r#"{"dependencies":{"foo":"^1.0.0"}}"#);
    f.write(
        "package-lock.json",
        r#"{"packages":{"":{},"node_modules/bar":{"version":"1.0.0"}}}"#,
    );
    f.write("other/package.json", r#"{"dependencies":["wrong"]}"#);
    let a = f.scan();
    assert!(a
        .files
        .iter()
        .any(|r| r.path == "other/package.json" && r.status == "malformed"));
    assert!(plan(&a, &Inventory::default())
        .issues
        .iter()
        .any(|i| i.code == "manifest_lock_delta"));
}
#[test]
fn native_architecture_mismatch_requires_review() {
    let inv = Inventory {
        native_architecture: Some("x64".into()),
        candidates: vec![Candidate {
            tool: "node".into(),
            path: "example".into(),
            architecture: Some("arm64".into()),
            version: Some("22.0.0".into()),
            evidence: "fixture".into(),
            wrapper: false,
        }],
        ..Default::default()
    };
    let p = preset_plan("node", Some("22.0.0"), &inv).unwrap();
    assert!(p
        .checks
        .iter()
        .any(|c| c.tool == "node" && c.status == "architecture_review"));
}
#[cfg(windows)]
#[test]
fn hardlinked_manifest_rejected() {
    let f = Fixture::new();
    let outside = Fixture::new();
    outside.write(
        "secret.txt",
        r#"{"dependencies":{"SHOULD_NOT_READ":"1.0.0"}}"#,
    );
    fs::hard_link(outside.0.join("secret.txt"), f.0.join("package.json")).unwrap();
    let a = f.scan();
    assert!(!req(&a, "SHOULD_NOT_READ", Kind::Direct));
    assert!(a
        .files
        .iter()
        .any(|r| r.status == "linked_or_unverified_handle"));
}
#[test]
fn oversized_manifest_is_not_read() {
    let f = Fixture::new();
    let file = fs::File::create(f.0.join("package.json")).unwrap();
    file.set_len(24 * 1024 * 1024 + 1).unwrap();
    drop(file);
    let a = f.scan();
    assert!(a
        .files
        .iter()
        .any(|r| r.status == "too_large" && r.sha256.is_none()));
    assert!(a.requirements.is_empty())
}
#[test]
fn deeply_nested_yaml_rejected() {
    let f = Fixture::new();
    f.write(
        "pubspec.yaml",
        &format!(
            "name: example\nvalue: {}0{}\n",
            "[".repeat(60),
            "]".repeat(60)
        ),
    );
    let a = f.scan();
    assert!(a.files.iter().any(|r| r.status == "malformed"));
}

#[test]
fn installed_evidence_distinguishes_match_mismatch_unobserved() {
    let f = Fixture::new();
    f.write(
        "package.json",
        r#"{"dependencies":{"react":"^19.0.0","missing":"1.0.0"}}"#,
    );
    f.write(
        "node_modules/react/package.json",
        r#"{"name":"react","version":"18.3.0","scripts":{"install":"must-not-run"}}"#,
    );
    f.write("composer.json", r#"{"require":{"example/lib":"^1.2"}}"#);
    f.write(
        "vendor/composer/installed.json",
        r#"{"packages":[{"name":"example/lib","version":"1.3.0"}]}"#,
    );
    f.write(
        "pyproject.toml",
        "[project]\nname='sample'\nrequires-python='>=3.10'\ndependencies=['My_Package>=2.0']\n",
    );
    f.write(
        ".venv/Lib/site-packages/my_package-2.1.dist-info/METADATA",
        "Name: my-package\nVersion: 2.1\n\n",
    );
    let a = f.scan();
    let status = |n: &str| {
        a.installed
            .iter()
            .find(|x| x.name == n)
            .unwrap()
            .status
            .as_str()
    };
    assert_eq!(status("react"), "installed_metadata_mismatch");
    assert_eq!(status("missing"), "not_observed");
    assert_eq!(status("example/lib"), "installed_metadata_match");
    assert_eq!(status("My_Package"), "installed_metadata_match");
    assert!(!f.0.join("must-not-run").exists());
}
#[test]
fn npm_snapshot_is_bound_to_scan_hash() {
    let f = Fixture::new();
    f.write("package.json", r#"{"name":"app","version":"1.0.0"}"#);
    f.write(
        "package-lock.json",
        r#"{"lockfileVersion":3,"packages":{"":{"name":"app","version":"1.0.0"}}}"#,
    );
    let a = f.scan();
    assert!(NpmSnapshot::prepare(&a).is_ok());
    f.write("package.json", r#"{"name":"app","version":"2.0.0"}"#);
    assert!(NpmSnapshot::prepare(&a).is_err());
}
#[test]
fn approved_probe_evidence_is_scoped() {
    let a = Analysis {
        requirements: vec![Requirement {
            module: ".".into(),
            ecosystem: Ecosystem::Php,
            kind: Kind::Extension,
            name: "ext-mbstring".into(),
            constraint: "*".into(),
            source: "composer.json".into(),
            conditional: false,
        }],
        ..Default::default()
    };
    let probe = ProbeEvidence {
        tool: "php".into(),
        path: "test".into(),
        sha256: "test".into(),
        status: "verified".into(),
        version: Some("8.4.0".into()),
        extensions: vec!["mbstring".into()],
        extension_versions: [("mbstring".into(), "8.4.0".into())].into_iter().collect(),
        mode: "clean".into(),
        elapsed_ms: 1,
    };
    let mut i = Inventory {
        probes: vec![probe],
        ..Default::default()
    };
    assert_eq!(
        plan(&a, &i)
            .checks
            .iter()
            .find(|c| c.tool == "ext-mbstring")
            .unwrap()
            .status,
        "unverified"
    );
    i.probes[0].mode = "configured".into();
    assert_eq!(
        plan(&a, &i)
            .checks
            .iter()
            .find(|c| c.tool == "ext-mbstring")
            .unwrap()
            .status,
        "probe_match"
    );
}

#[test]
fn npm_workspace_snapshot_binds_child_manifest_and_rejects_external_link() {
    let f = Fixture::new();
    f.write(
        "package.json",
        r#"{"name":"root","version":"1.0.0","private":true,"workspaces":["packages/*"]}"#,
    );
    f.write(
        "packages/a/package.json",
        r#"{"name":"du-a","version":"1.0.0","scripts":{"postinstall":"never-run"}}"#,
    );
    f.write("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{"name":"root","version":"1.0.0","workspaces":["packages/*"]},"node_modules/du-a":{"resolved":"packages/a","link":true},"packages/a":{"name":"du-a","version":"1.0.0"}}}"#);
    let a = f.scan();
    let snap = NpmSnapshot::prepare(&a).unwrap();
    assert_eq!(snap.workspace_count(), 1);
    assert!(snap.workspace_sha256().is_some());
    f.write(
        "packages/a/package.json",
        r#"{"name":"du-a","version":"2.0.0"}"#,
    );
    assert!(NpmSnapshot::prepare(&a).is_err());
    assert!(NpmSnapshot::prepare(&f.scan()).is_err());
    f.write(
        "packages/a/package.json",
        r#"{"name":"du-a","version":"1.0.0"}"#,
    );
    f.write("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{"name":"root","version":"1.0.0","workspaces":["packages/*"]},"node_modules/du-a":{"resolved":"../../outside","link":true},"packages/a":{"name":"du-a","version":"1.0.0"}}}"#);
    assert!(NpmSnapshot::prepare(&f.scan()).is_err());
}
#[test]
fn npm_recursive_workspace_glob_is_not_supported() {
    let f = Fixture::new();
    f.write(
        "package.json",
        r#"{"name":"root","version":"1.0.0","workspaces":["**/packages/*"]}"#,
    );
    f.write("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{"name":"root","version":"1.0.0","workspaces":["**/packages/*"]}}}"#);
    assert!(NpmSnapshot::prepare(&f.scan()).is_err());
}

#[test]
fn declared_script_guidance_is_fixed_and_blockers_prevent_run_hints() {
    let f = Fixture::new();
    f.write("package.json",r#"{"name":"example","version":"1.0.0","scripts":{"dev":"node server.js","build":"tsc","start":"node dist/index.js","evil;cmd":"SECRET_COMMAND"},"packageManager":"npm@11.0.0","dependencies":{"express":"^5.0.0"}}"#);
    f.write(
        "package-lock.json",
        r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"express":"^5.0.0"}}}}"#,
    );
    let a = f.scan();
    let p = plan(&a, &Inventory::default());
    assert!(p.instructions.iter().any(|x| x.command == "npm run build"));
    assert!(p.instructions.iter().any(|x| x.command == "npm run dev"));
    assert!(!serde_json::to_string(&p)
        .unwrap()
        .contains("SECRET_COMMAND"));
    assert!(!p.executable);
    f.write("yarn.lock", "# yarn lockfile v1\n");
    assert!(plan(&f.scan(), &Inventory::default())
        .instructions
        .is_empty());
}
#[test]
fn laravel_serve_hint_requires_artisan_and_manifest() {
    let f = Fixture::new();
    f.write(
        "composer.json",
        r#"{"require":{"php":"^8.3","laravel/framework":"^13.0"}}"#,
    );
    assert!(plan(&f.scan(), &Inventory::default())
        .instructions
        .is_empty());
    f.write("artisan", "<?php /* Never execute during scan */");
    assert!(plan(&f.scan(), &Inventory::default())
        .instructions
        .iter()
        .any(|x| x.command == "php artisan serve"));
}

#[test]
fn selected_framework_requirement_conflicts_with_runtime() {
    let target = targets().into_iter().find(|t| t.id == "laravel").unwrap();
    let mut p = preset_plan("laravel", Some("8.2.0"), &Inventory::default()).unwrap();
    let reqs = [
        ("php".to_string(), "^8.3".to_string()),
        ("ext-mbstring".to_string(), "*".to_string()),
    ]
    .into_iter()
    .collect();
    apply_framework_requirements(&mut p, &target, Some("8.2.0"), &reqs, &Inventory::default());
    assert!(p
        .issues
        .iter()
        .any(|i| i.code == "framework_runtime_conflict" && i.severity == "blocker"));
    assert!(p.checks.iter().any(|c| c.tool == "ext-mbstring"));
    assert!(!p.executable);
}

#[test]
fn cargo_exact_lock_edges_preserve_qualified_source_and_version() {
    let f = Fixture::new();
    f.write(
        "Cargo.lock",
        r#"version=4
[[package]]
name="app"
version="0.1.0"
dependencies=["dup 1.0.0 (registry+https://example.invalid/SECRET)", "dup 2.0.0", "missing", "dup"]
[[package]]
name="dup"
version="1.0.0"
source="registry+https://example.invalid/SECRET"
[[package]]
name="dup"
version="1.0.0"
source="registry+https://other.invalid/index"
[[package]]
name="dup"
version="2.0.0"
"#,
    );
    let a = f.scan();
    assert_eq!(a.edges.len(), 4);
    assert!(a
        .edges
        .iter()
        .any(|e| e.candidate.as_deref() == Some("entry-1") && e.status == "exact_lock_reference"));
    assert!(a
        .edges
        .iter()
        .any(|e| e.candidate.as_deref() == Some("entry-3") && e.status == "exact_lock_reference"));
    assert!(a.edges.iter().any(|e| e.status == "ambiguous"));
    assert!(a.edges.iter().any(|e| e.status == "unresolved"));
    assert!(!serde_json::to_string(&a).unwrap().contains("SECRET"));
}
#[test]
fn nuget_lock_edges_are_framework_scoped_and_case_insensitive() {
    let f = Fixture::new();
    f.write("packages.lock.json",r#"{"version":1,"dependencies":{"net8.0":{"A":{"resolved":"1.0","dependencies":{"b":"1.0"}},"B":{"resolved":"1.0"}},"net9.0":{"A":{"resolved":"2.0","dependencies":{"B":"2.0"}},"B":{"resolved":"2.0"}}}}"#);
    let a = f.scan();
    assert_eq!(a.edges.len(), 2);
    assert!(a
        .edges
        .iter()
        .any(|e| e.from == "entry-0" && e.candidate.as_deref() == Some("entry-1")));
    assert!(a
        .edges
        .iter()
        .any(|e| e.from == "entry-2" && e.candidate.as_deref() == Some("entry-3")));
}
#[test]
fn pnpm_v9_keeps_peer_snapshot_identity_and_rejects_external_links() {
    let f = Fixture::new();
    f.write(
        "pnpm-lock.yaml",
        r#"lockfileVersion: '9.0'
packages:
  foo@1.0.0: {}
snapshots:
  app@1.0.0:
    dependencies:
      foo: 1.0.0(peer@2.0.0)
      local: link:../private
  foo@1.0.0(peer@1.0.0): {}
  foo@1.0.0(peer@2.0.0): {}
"#,
    );
    let a = f.scan();
    assert_eq!(a.locked.len(), 3);
    assert!(a.edges.iter().any(|e| e.dependency == "foo"
        && e.candidate.as_deref() == Some("entry-2")
        && e.status == "exact_lock_reference"));
    assert!(a.edges.iter().any(|e| e.dependency == "local"
        && e.status == "unsupported_reference"
        && e.candidate.is_none()));
}

#[test]
fn local_transitive_lock_evidence_preserves_nested_paths_and_optional_scope() {
    let f = Fixture::new();
    f.write("package.json", r#"{"dependencies":{"a":"1.0.0"}}"#);
    f.write("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{},"node_modules/a":{"version":"1.0.0","dependencies":{"b":"2.0.0"}},"node_modules/b":{"version":"1.0.0"},"node_modules/a/node_modules/b":{"version":"2.0.0"},"node_modules/optional":{"version":"1.0.0","optional":true}}}"#);
    f.write(
        "node_modules/a/package.json",
        r#"{"name":"a","version":"1.0.0"}"#,
    );
    f.write(
        "node_modules/b/package.json",
        r#"{"name":"b","version":"1.0.0"}"#,
    );
    f.write(
        "node_modules/a/node_modules/b/package.json",
        r#"{"name":"b","version":"3.0.0"}"#,
    );
    f.write("composer.lock",r#"{"packages":[{"name":"vendor/a","version":"v1.0.0","require":{"vendor/b":"^1"}},{"name":"vendor/b","version":"v1.0.0"}]}"#);
    f.write(
        "vendor/composer/installed.json",
        r#"{"packages":[{"name":"vendor/a","version":"1.0.0"}]}"#,
    );
    let a = f.scan();
    assert!(a
        .lock_installed
        .iter()
        .any(|r| r.locator == "node_modules/a/node_modules/b"
            && r.status == "lock_metadata_mismatch"));
    assert!(a
        .lock_installed
        .iter()
        .any(|r| r.locator == "node_modules/b" && r.status == "lock_metadata_match"));
    assert!(a
        .lock_installed
        .iter()
        .any(|r| r.name == "optional" && r.status == "conditional_review"));
    assert!(a
        .lock_installed
        .iter()
        .any(|r| r.name == "vendor/a" && r.status == "lock_metadata_match"));
    assert!(a
        .lock_installed
        .iter()
        .any(|r| r.name == "vendor/b" && r.status == "not_observed"));
    assert!(!a.lock_installed_partial);
}
