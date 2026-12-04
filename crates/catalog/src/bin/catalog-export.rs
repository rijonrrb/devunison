use devunison_catalog::*;
use std::path::PathBuf;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(root) = args.first() else {
        return Err(Error::Invalid);
    };
    let root = PathBuf::from(root);
    std::fs::create_dir_all(&root).map_err(|_| Error::Cache)?;
    let catalog = catalog()?;
    std::fs::write(
        root.join("catalog-v1.json"),
        serde_json::to_vec_pretty(&catalog).map_err(|_| Error::Invalid)?,
    )
    .map_err(|_| Error::Cache)?;
    let live = args.iter().any(|x| x == "--live");
    let scheduled = args.iter().any(|x| x == "--daily");
    let mut results = Vec::new();
    // Each provider uses an independent local SQLite connection; no shared network lock.
    let mut views = Vec::new();
    for batch in Provider::ALL.chunks(4) {
        let results = std::thread::scope(|scope| {
            let jobs: Vec<_> = batch
                .iter()
                .copied()
                .map(|p| {
                    let path = root.join("catalog-cache.sqlite3");
                    scope.spawn(move || -> Result<View> {
                        let mut cache = Cache::open(&path)?;
                        if scheduled
                            && observations::Daily::open(&path)?.claim_provider(p, now())?
                        {
                            cache.refresh(p, now(), false, &Http::with_cache(&path)?)
                        } else if live && !scheduled {
                            cache.refresh(p, now(), true, &Http::with_cache(&path)?)
                        } else {
                            cache.read(p, now())
                        }
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|t| t.join().map_err(|_| Error::Network).and_then(|v| v))
                .collect::<Result<Vec<_>>>()
        })?;
        views.extend(results);
    }
    for v in views {
        let summary = serde_json::json!({"provider":v.provider,"status":v.status,"error":v.error,"count":v.snapshot.as_ref().map(|s|s.releases.len()).unwrap_or(0),"latest_stable":v.snapshot.as_ref().and_then(|s|latest(s,false)).map(|r|&r.version),"latest_lts":v.snapshot.as_ref().and_then(|s|latest(s,true)).map(|r|&r.version)});
        println!("{}", summary);
        results.push(v);
    }
    let path = root.join("catalog-cache.sqlite3");
    let daily = observations::Daily::open(&path)?;
    if live || scheduled {
        daily.refresh_supplemental(false)?
    }
    let observations = daily.observations(&path, now())?.observations;
    let data = serde_json::json!({"schema_version":1,"catalog_revision":catalog.revision,"providers":results,"observations":observations});
    std::fs::write(
        root.join("releases-v1.json"),
        serde_json::to_vec_pretty(&data).map_err(|_| Error::Invalid)?,
    )
    .map_err(|_| Error::Cache)?;
    Ok(())
}
