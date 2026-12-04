use devunison_dependencies::{analyze, Candidate, PipEntry, PreparedProbe, PythonMetadataSnapshot};
use std::path::Path;
fn fail(e: &str) -> ! {
    eprintln!("{e}");
    std::process::exit(1)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 5 {
        eprintln!(
            "Usage: dependency-python PROJECT BASE_PYTHON SCRATCH PYTHON_SHA256 PIP_ENTRY_SHA256"
        );
        std::process::exit(2)
    }
    let scan = analyze(Path::new(&a[0])).unwrap_or_else(|_| fail("analysis_failed"));
    let snap = PythonMetadataSnapshot::prepare(&scan).unwrap_or_else(|e| fail(e));
    let python = PreparedProbe::prepare(
        &Candidate {
            tool: "python".into(),
            path: a[1].clone(),
            architecture: None,
            version: None,
            evidence: "operator selected".into(),
            wrapper: false,
        },
        "clean",
    )
    .unwrap_or_else(|e| fail(e));
    let pip = PipEntry::prepare(&python).unwrap_or_else(|e| fail(e));
    if !python.sha256().eq_ignore_ascii_case(&a[3]) || !pip.sha256().eq_ignore_ascii_case(&a[4]) {
        fail("fingerprint_mismatch")
    }
    let result = snap.run(python, pip, Path::new(&a[2]));
    println!("{}", serde_json::to_string(&result).expect("serialize"));
    if result.status != "native_python_metadata_passed" {
        std::process::exit(1)
    }
}
