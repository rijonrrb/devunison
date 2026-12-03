use devunison_dependencies::{analyze, Candidate, NpmSnapshot, PreparedProbe};
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 4 {
        eprintln!("Usage: dependency-resolve PROJECT NODE_EXE SCRATCH EXPECTED_SHA256");
        std::process::exit(2)
    }
    let fail = |s: &str| {
        eprintln!("{s}");
        std::process::exit(1)
    };
    let analysis = analyze(Path::new(&a[0])).unwrap_or_else(|_| {
        fail("analysis_failed");
        unreachable!()
    });
    let snapshot = NpmSnapshot::prepare(&analysis).unwrap_or_else(|e| {
        fail(e);
        unreachable!()
    });
    let c = Candidate {
        tool: "node".into(),
        path: a[1].clone(),
        architecture: None,
        version: None,
        evidence: "explicit operator selection".into(),
        wrapper: false,
    };
    let p = PreparedProbe::prepare(&c, "clean").unwrap_or_else(|e| {
        fail(e);
        unreachable!()
    });
    if !p.sha256().eq_ignore_ascii_case(&a[3]) {
        fail("fingerprint_mismatch")
    }
    let result = snapshot.run(p, Path::new(&a[2]));
    println!("{}", serde_json::to_string(&result).expect("serialize"));
    if result.status != "native_dry_run_passed" {
        std::process::exit(1)
    }
}
