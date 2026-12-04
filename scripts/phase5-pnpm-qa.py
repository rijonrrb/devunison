import pathlib,subprocess,os,json,hashlib,uuid,argparse
parser=argparse.ArgumentParser();parser.add_argument("--node",type=pathlib.Path,required=True);parser.add_argument("--pnpm",type=pathlib.Path,required=True);args=parser.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("pnpm-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
node=args.node.resolve(strict=True);pnpm=args.pnpm.resolve(strict=True);exe=root/"target/debug/dependency-pnpm.exe"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
results=[]
for case in ("empty","registry","stale","peer-context","bad-reference","workspace","private-url","pin-mismatch","config"):
 d=base/case;d.mkdir()
 m={"name":"fixture","version":"1.0.0","private":True,"packageManager":"pnpm@10.28.0","scripts":{"preinstall":"node -e \"process.exit(99)\""}}
 l={"lockfileVersion":"9.0","settings":{"autoInstallPeers":True,"excludeLinksFromLockfile":False},"importers":{".":{}}}
 integrity="sha512-"+"A"*86+"=="
 if case not in ("empty","workspace","pin-mismatch","config"):
  m["dependencies"]={"is-number":"^7.0.0"}
  l["importers"]["."]={"dependencies":{"is-number":{"specifier":"^7.0.0","version":"7.0.0"}}}
  l["packages"]={"is-number@7.0.0":{"resolution":{"integrity":integrity}}}
  l["snapshots"]={"is-number@7.0.0":{}}
 if case=="stale":m["dependencies"]["is-number"]="^6.0.0"
 if case=="peer-context":
  m["dependencies"]["peer"]="^1.0.0"
  l["importers"]["."]["dependencies"]["peer"]={"specifier":"^1.0.0","version":"1.0.0(is-number@7.0.0)"}
  l["packages"]["peer@1.0.0"]={"resolution":{"integrity":integrity},"peerDependencies":{"is-number":"^7.0.0"}}
  l["snapshots"]["peer@1.0.0(is-number@7.0.0)"]={"dependencies":{"is-number":"7.0.0"}}
 if case=="bad-reference":l["importers"]["."]["dependencies"]["is-number"]["version"]="9.0.0"
 if case=="workspace":l["importers"]["other"]={}
 if case=="private-url":m["dependencies"]["is-number"]="https://private.invalid/a.tgz"
 if case=="pin-mismatch":m["packageManager"]="pnpm@10.27.0"
 if case=="config":(d/".pnpmfile.cjs").write_text("throw Error('must never execute')")
 (d/"package.json").write_text(json.dumps(m));(d/"pnpm-lock.yaml").write_text(json.dumps(l))
 before={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 env=os.environ.copy();env.update(TEMP=str(scratch),TMP=str(scratch))
 r=subprocess.run([str(exe),str(d),str(node),str(pnpm),str(scratch),sha(node),sha(pnpm)],cwd=root,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=65)
 after={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 try:v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 exp={"empty":"native_pnpm_frozen_lock_passed","registry":"native_pnpm_frozen_lock_passed","stale":"native_review","peer-context":"native_pnpm_frozen_lock_passed","bad-reference":"unsupported_pnpm_importers","workspace":"unsupported_pnpm_importers","private-url":"unsupported_pnpm_manifest","pin-mismatch":"manager_pin_mismatch","config":"manager_or_config_review"}[case]
 row={"case":case,"status":v.get("status"),"expected":exp,"exit":r.returncode,"source_unchanged":before==after,"pass":v.get("status")==exp and before==after and (r.returncode==0)==exp.endswith("_passed")}
 results.append(row);print(json.dumps(row),flush=True)
(base/"summary.json").write_text(json.dumps(results,indent=2))
print("Evidence:",base)
if not all(r["pass"] for r in results):raise SystemExit(1)
