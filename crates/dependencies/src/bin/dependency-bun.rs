use devunison_dependencies::{analyze, BunSnapshot, Candidate, PreparedProbe};
use std::path::Path;
fn fail(e: &str) -> ! {
    eprintln!("{e}");
    std::process::exit(1)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 4 {
        eprintln!("Usage: dependency-bun PROJECT BUN_EXE SCRATCH BUN_SHA256");
        std::process::exit(2)
    }
    let scan = analyze(Path::new(&a[0])).unwrap_or_else(|_| fail("analysis_failed"));
    let snap = BunSnapshot::prepare(&scan).unwrap_or_else(|e| fail(e));
    let bun = PreparedProbe::prepare(
        &Candidate {
            tool: "bun".into(),
            path: a[1].clone(),
            architecture: None,
            version: None,
            evidence: "explicit selection".into(),
            wrapper: false,
        },
        "clean",
    )
    .unwrap_or_else(|e| fail(e));
    if !bun.sha256().eq_ignore_ascii_case(&a[3]) {
        fail("fingerprint_mismatch")
    }
    let r = snap.run(bun, Path::new(&a[2]));
    println!("{}", serde_json::to_string(&r).expect("serialize"));
    if r.status != "native_bun_frozen_lock_passed" {
        std::process::exit(1)
    }
}
