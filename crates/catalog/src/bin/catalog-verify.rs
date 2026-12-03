use devunison_catalog::*;
use std::path::PathBuf;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let root = PathBuf::from(args.first().ok_or(Error::Invalid)?);
    std::fs::create_dir_all(&root).map_err(|_| Error::Cache)?;
    let selected: Vec<_> = Provider::ALL
        .into_iter()
        .filter(|p| args.len() == 1 || args[1..].iter().any(|id| id == p.id()))
        .collect();
    if selected.is_empty() || args.len() > 1 && selected.len() != args.len() - 1 {
        return Err(Error::Invalid);
    }
    for chunk in selected.chunks(4) {
        std::thread::scope(|scope| {
            let tasks:Vec<_>=chunk.iter().copied().map(|p|{
    let root=&root;
    scope.spawn(move ||{
     let result=(||->Result<View>{
      let db=root.join(format!("{}.sqlite3",p.id()));
      Cache::open(&db)?.refresh(p,now(),true,&Http::with_cache(&db)?)
     })();
     let summary=match result{
      Ok(v)=>serde_json::json!({"provider":p.id(),"status":v.status,"error":v.error,"count":v.snapshot.as_ref().map(|s|s.releases.len()),"stable":v.snapshot.as_ref().and_then(|s|latest(s,false)).map(|r|&r.version),"requirements":v.snapshot.as_ref().and_then(|s|latest(s,false)).map(|r|&r.requirements)}),
      Err(e)=>serde_json::json!({"provider":p.id(),"status":"failed","error":e.to_string()})
     };
     println!("{}",summary);
     let _=std::fs::write(root.join(format!("{}.json",p.id())),serde_json::to_vec_pretty(&summary).unwrap_or_default());
    })
   }).collect();
            for t in tasks {
                t.join().map_err(|_| Error::Network)?;
            }
            Ok::<(), Error>(())
        })?;
    }
    Ok(())
}
