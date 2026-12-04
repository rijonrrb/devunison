use devunison_dependencies::{analyze, Candidate, GoSnapshot, PreparedProbe};
use std::path::Path;
fn fail(e: &str) -> ! {
    eprintln!("{e}");
    std::process::exit(1)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 5 {
        eprintln!("Usage: dependency-go PROJECT GO_EXE CACHE_OR_DASH SCRATCH GO_SHA256");
        std::process::exit(2)
    }
    let scan = analyze(Path::new(&a[0])).unwrap_or_else(|_| fail("analysis_failed"));
    let snap = GoSnapshot::prepare(&scan).unwrap_or_else(|e| fail(e));
    let go = PreparedProbe::prepare(
        &Candidate {
            tool: "go".into(),
            path: a[1].clone(),
            architecture: None,
            version: None,
            evidence: "explicit selection".into(),
            wrapper: false,
        },
        "clean",
    )
    .unwrap_or_else(|e| fail(e));
    if !go.sha256().eq_ignore_ascii_case(&a[4]) {
        fail("fingerprint_mismatch")
    }
    let cache = snap
        .cache(if a[2] == "-" {
            None
        } else {
            Some(Path::new(&a[2]))
        })
        .unwrap_or_else(|e| fail(e));
    let r = snap.run(go, cache, Path::new(&a[3]));
    println!("{}", serde_json::to_string(&r).expect("serialize"));
    if r.status != "native_go_graph_passed" {
        std::process::exit(1)
    }
}
