import pathlib,subprocess,json,hashlib,uuid,argparse,os
p=argparse.ArgumentParser();p.add_argument("--bun",required=True,type=pathlib.Path);p.add_argument("--registry-lock",required=True,type=pathlib.Path);p.add_argument("--version",required=True);args=p.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("bun-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
bun=args.bun.resolve(strict=True);exe=root/"target/debug/dependency-bun.exe"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
cases=[]
for case in ("registry","stale","external-url","workspace","pin-mismatch","config","lock-source","bad-integrity"):
 d=base/case;d.mkdir()
 m={"name":"fixture","version":"1.0.0","private":True,"packageManager":"bun@"+args.version,"dependencies":{"is-number":"^7.0.0"},"scripts":{"postinstall":"bun -e \"process.exit(99)\""}}
 lock=args.registry_lock.read_text()
 if case=="stale":m["dependencies"]["is-number"]="^6.0.0"
 if case=="external-url":m["dependencies"]["is-number"]="https://private.invalid/a.tgz"
 if case=="workspace":m["workspaces"]=["packages/*"]
 if case=="pin-mismatch":m["packageManager"]="bun@1.0.0"
 if case=="config":(d/"bunfig.toml").write_text("[install]\nregistry='https://private.invalid'\n")
 if case=="lock-source":lock=lock.replace('"is-number@7.0.0", ""','"is-number@7.0.0", "https://private.invalid/a.tgz"')
 if case=="bad-integrity":lock=lock.replace("sha512-41","sha512-!")
 (d/"package.json").write_text(json.dumps(m));(d/"bun.lock").write_text(lock)
 before={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 env=os.environ.copy();env.update(TEMP=str(scratch),TMP=str(scratch))
 r=subprocess.run([str(exe),str(d),str(bun),str(scratch),sha(bun)],cwd=root,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=50)
 after={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 try:v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 exp={"registry":"native_bun_frozen_lock_passed","stale":"native_review","external-url":"unsupported_bun_manifest","workspace":"unsupported_bun_manifest","pin-mismatch":"manager_pin_mismatch","config":"manager_or_config_review","lock-source":"unsupported_bun_resolution","bad-integrity":"unsupported_bun_resolution"}[case]
 row={"case":case,"status":v.get("status"),"expected":exp,"exit":r.returncode,"source_unchanged":before==after,"pass":v.get("status")==exp and before==after and (r.returncode==0)==exp.endswith("_passed")}
 cases.append(row);print(json.dumps(row),flush=True)
(base/"summary.json").write_text(json.dumps(cases,indent=2));print("Evidence:",base)
if not all(r["pass"] for r in cases):raise SystemExit(1)
