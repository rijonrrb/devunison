use devunison_catalog::{now, observations::Daily, Error, Result};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let path = std::path::PathBuf::from(args.first().ok_or(Error::Invalid)?);
    if !path.is_absolute() {
        return Err(Error::Invalid);
    }
    let daily = Daily::open(&path)?;
    if args.iter().any(|a| a == "--refresh") {
        daily.refresh_supplemental(false)?
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&daily.observations(&path, now())?)
            .map_err(|_| Error::Invalid)?
    );
    Ok(())
}
