use devunison_dependencies::{analyze, Candidate, ComposerPhar, ComposerSnapshot, PreparedProbe};
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 6 {
        eprintln!("Usage: dependency-composer PROJECT PHP_EXE COMPOSER_PHAR SCRATCH PHP_SHA256 PHAR_SHA256");
        std::process::exit(2)
    }
    fn fail(e: &str) -> ! {
        eprintln!("{e}");
        std::process::exit(1)
    }
    let scan = analyze(Path::new(&a[0])).unwrap_or_else(|_| fail("analysis_failed"));
    let snap = ComposerSnapshot::prepare(&scan).unwrap_or_else(|e| fail(e));
    let php = PreparedProbe::prepare(
        &Candidate {
            tool: "php".into(),
            path: a[1].clone(),
            architecture: None,
            version: None,
            evidence: "operator selected".into(),
            wrapper: false,
        },
        "configured",
    )
    .unwrap_or_else(|e| fail(e));
    let phar = ComposerPhar::prepare(Path::new(&a[2])).unwrap_or_else(|e| fail(e));
    if !php.sha256().eq_ignore_ascii_case(&a[4]) || !phar.sha256().eq_ignore_ascii_case(&a[5]) {
        fail("fingerprint_mismatch")
    }
    let result = snap.run(php, phar, Path::new(&a[3]));
    println!("{}", serde_json::to_string(&result).expect("serialize"));
    if result.status != "native_composer_validation_passed" {
        std::process::exit(1)
    }
}
