// Owner-operated diagnostic CLI; the explicit path and expected digest must be supplied.
use devunison_dependencies::{Candidate, PreparedProbe};
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 5 {
        eprintln!("Usage: dependency-probe TOOL EXE CLEAN_OR_CONFIGURED SCRATCH SHA256");
        std::process::exit(2)
    }
    let c = Candidate {
        tool: args[0].clone(),
        path: args[1].clone(),
        architecture: None,
        version: None,
        evidence: "operator-selected installation".into(),
        wrapper: false,
    };
    let p = match PreparedProbe::prepare(&c, &args[2]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    };
    if !p.sha256().eq_ignore_ascii_case(&args[4]) {
        eprintln!("Fingerprint mismatch");
        std::process::exit(1)
    }
    let result = p.run(Path::new(&args[3]));
    println!("{}", serde_json::to_string(&result).expect("serialize"));
    if result.status != "verified" {
        std::process::exit(1)
    }
}
