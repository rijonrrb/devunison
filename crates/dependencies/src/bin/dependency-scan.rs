use std::path::PathBuf;
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let inventory = devunison_dependencies::discover();
    if args.is_empty() {
        println!(
            "{}",
            serde_json::to_string_pretty(&inventory).expect("serialize")
        );
        return;
    }
    if args.len() != 1 {
        eprintln!("Usage: dependency-scan [absolute project folder]");
        std::process::exit(2)
    }
    let root = PathBuf::from(&args[0]);
    match devunison_dependencies::analyze(&root) {
        Ok(a) => {
            let plan = devunison_dependencies::plan(&a, &inventory);
            println!(
                "{}",
                serde_json::json!({"analysis":a,"inventory":inventory,"plan":plan})
            )
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
