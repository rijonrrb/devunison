use devunison_dependencies::{analyze, Candidate, PreparedProbe, YarnEntry, YarnSnapshot};
use std::path::Path;
fn fail(e: &str) -> ! {
    eprintln!("{e}");
    std::process::exit(1)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 6 {
        eprintln!(
            "Usage: dependency-yarn PROJECT NODE_EXE YARN_BUNDLE SCRATCH NODE_SHA256 YARN_SHA256"
        );
        std::process::exit(2)
    }
    let scan = analyze(Path::new(&a[0])).unwrap_or_else(|_| fail("analysis_failed"));
    let snap = YarnSnapshot::prepare(&scan).unwrap_or_else(|e| fail(e));
    let node = PreparedProbe::prepare(
        &Candidate {
            tool: "node".into(),
            path: a[1].clone(),
            architecture: None,
            version: None,
            evidence: "explicit operator selection".into(),
            wrapper: false,
        },
        "clean",
    )
    .unwrap_or_else(|e| fail(e));
    let yarn = YarnEntry::prepare(Path::new(&a[2])).unwrap_or_else(|e| fail(e));
    if !node.sha256().eq_ignore_ascii_case(&a[4]) || !yarn.sha256().eq_ignore_ascii_case(&a[5]) {
        fail("fingerprint_mismatch")
    }
    let r = snap.run(node, yarn, Path::new(&a[3]));
    println!("{}", serde_json::to_string(&r).expect("serialize"));
    if r.status != "native_yarn_lock_passed" {
        std::process::exit(1)
    }
}
