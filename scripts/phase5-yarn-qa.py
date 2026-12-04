import pathlib,subprocess,json,hashlib,uuid,argparse,os
parser=argparse.ArgumentParser();parser.add_argument("--node",type=pathlib.Path,required=True);parser.add_argument("--yarn",type=pathlib.Path,required=True);parser.add_argument("--registry-lock",type=pathlib.Path,required=True);args=parser.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("yarn-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
node=args.node.resolve(strict=True);yarn=args.yarn.resolve(strict=True);exe=root/"target/debug/dependency-yarn.exe"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
empty='''__metadata:
  version: 8
  cacheKey: 10c0
"fixture@workspace:.":
  version: 0.0.0-use.local
  resolution: "fixture@workspace:."
  languageName: unknown
  linkType: soft
'''
results=[]
for case in ("empty","registry","stale","private-url","workspace","manager-pin","config","patch","changed-graph"):
 d=base/case;d.mkdir()
 manifest={"name":"fixture","version":"1.0.0","private":True,"packageManager":"yarn@4.12.0","scripts":{"postinstall":"node -e \"process.exit(99)\""}}
 lock=empty
 if case in ("registry","stale","changed-graph"):
  manifest["dependencies"]={"is-number":"^7.0.0"}
  lock=args.registry_lock.read_text()
 if case=="stale":manifest["dependencies"]["is-number"]="^6.0.0"
 if case=="private-url":manifest["dependencies"]={"demo":"https://private.invalid/a.tgz"}
 if case=="workspace":manifest["workspaces"]=["packages/*"]
 if case=="manager-pin":manifest["packageManager"]="yarn@4.11.0"
 if case=="config":(d/".yarnrc.yml").write_text("yarnPath: evil.cjs")
 if case=="patch":lock+='\n"demo@patch:evil":\n  version: 1.0.0\n'
 if case=="changed-graph":lock=lock.replace('  languageName: node','  dependencies:\n    extra: "npm:^1.0.0"\n  languageName: node')
 (d/"package.json").write_text(json.dumps(manifest));(d/"yarn.lock").write_text(lock)
 before={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 env=os.environ.copy();env.update(TEMP=str(scratch),TMP=str(scratch))
 r=subprocess.run([str(exe),str(d),str(node),str(yarn),str(scratch),sha(node),sha(yarn)],cwd=root,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=70)
 after={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 try:v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 expected={"empty":"native_yarn_lock_passed","registry":"native_yarn_lock_passed","stale":"native_review","private-url":"unsupported_yarn_manifest","workspace":"unsupported_yarn_manifest","manager-pin":"manager_pin_mismatch","config":"manager_or_config_review","patch":"unsupported_yarn_descriptor","changed-graph":"native_review"}[case]
 row={"case":case,"status":v.get("status"),"expected":expected,"exit":r.returncode,"source_unchanged":before==after,"pass":v.get("status")==expected and before==after and (r.returncode==0)==expected.endswith("_passed")}
 results.append(row);print(json.dumps(row),flush=True)
(base/"summary.json").write_text(json.dumps(results,indent=2))
print("Evidence:",base)
if not all(r["pass"] for r in results):raise SystemExit(1)
