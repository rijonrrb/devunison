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
