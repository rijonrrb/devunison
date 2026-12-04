import pathlib,subprocess,json,hashlib,uuid,argparse,os,shutil
parser=argparse.ArgumentParser();parser.add_argument("--go",type=pathlib.Path,required=True);parser.add_argument("--fixture",type=pathlib.Path,required=True);parser.add_argument("--cache",type=pathlib.Path,required=True);args=parser.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("go-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
go=args.go.resolve(strict=True);exe=root/"target/debug/dependency-go.exe"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
cases=[]
for case in ("empty","transitive","bad-checksum","missing-cache","replace","workspace","missing-sum","stale-go-version"):
 d=base/case;d.mkdir();cache=args.cache
 if case=="empty":(d/"go.mod").write_text("module example.test/fixture\n\ngo 1.23.0\n");cache=None
 else:
  for n in ("go.mod","go.sum"):shutil.copyfile(args.fixture/n,d/n)
 if case=="bad-checksum":
  p=d/"go.sum";s=p.read_text();p.write_text(s.replace("h1:LzX7hefJvL54yjefDEDHNONDjII0t9xZLPXsUe+TKr0=","h1:"+"A"*43+"="))
 if case=="missing-cache":cache=base/"empty-cache";cache.mkdir()
 if case=="replace":p=d/"go.mod";p.write_text(p.read_text()+"\nreplace rsc.io/quote => ../private\n")
 if case=="workspace":(d/"go.work").write_text("go 1.23.0\nuse .\n")
 if case=="missing-sum":(d/"go.sum").unlink()
 if case=="stale-go-version":p=d/"go.mod";p.write_text(p.read_text().replace("1.23.0","999.0.0"))
 before={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 env=os.environ.copy();env.update(TEMP=str(scratch),TMP=str(scratch))
 r=subprocess.run([str(exe),str(d),str(go),str(cache) if cache else "-",str(scratch),sha(go)],cwd=root,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=50)
 after={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 try:v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 exp={"empty":"native_go_graph_passed","transitive":"native_go_graph_passed","bad-checksum":"go_mod_checksum_mismatch","missing-cache":"missing_go_cache_metadata","replace":"unsupported_go_manifest","workspace":"unsupported_go_workspace","missing-sum":"missing_go_mod_checksum","stale-go-version":"native_review"}[case]
 row={"case":case,"status":v.get("status"),"expected":exp,"exit":r.returncode,"source_unchanged":before==after,"edges":len(v.get("native_edges",[])),"pass":v.get("status")==exp and before==after and (r.returncode==0)==exp.endswith("_passed")}
 if case=="transitive":row["pass"]=row["pass"] and any(e["from"]=="rsc.io/quote@v1.5.2" and e["to"]=="rsc.io/sampler@v1.3.0" for e in v.get("native_edges",[]))
 cases.append(row);print(json.dumps(row),flush=True)
(base/"summary.json").write_text(json.dumps(cases,indent=2));print("Evidence:",base)
if not all(r["pass"] for r in cases):raise SystemExit(1)
