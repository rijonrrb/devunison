import pathlib,subprocess,os,json,hashlib,uuid,argparse
parser=argparse.ArgumentParser(description="Synthetic native pip metadata QA; use a trusted base Python with pip.")
parser.add_argument("--python",required=True,type=pathlib.Path)
args=parser.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("pip-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
python=args.python.resolve(strict=True);pip=python.parent/"Lib/site-packages/pip/__init__.py";exe=root/"target/debug/dependency-python.exe"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
results=[]
for case in ("valid","missing-transitive","wrong-version","python-incompatible","marker-not-applicable","pth-rejected","private-url-rejected"):
 d=base/case;site=d/".venv/Lib/site-packages";site.mkdir(parents=True)
 (d/"requirements.txt").write_text("demo>=1\n")
 def dist(name,version,extra=""):
  p=site/(name.replace("-","_")+"-"+version+".dist-info");p.mkdir()
  (p/"METADATA").write_text("Metadata-Version: 2.4\nName: "+name+"\nVersion: "+version+"\n"+extra+"\n")
 req="Requires-Dist: other>=2\n"
 if case=="marker-not-applicable":req="Requires-Dist: other>=2; python_version < '3.0'\n"
 if case=="private-url-rejected":req="Requires-Dist: other @ https://private.invalid/path\n"
 if case=="python-incompatible":req+="Requires-Python: >=999\n"
 dist("demo","1.0",req)
 if case not in ("missing-transitive","marker-not-applicable"):dist("other","1.0" if case=="wrong-version" else "2.0")
 if case=="pth-rejected":(site/"bad.pth").write_text("import sys; raise SystemExit(99)\n")
 before={str(p.relative_to(d)):sha(p) for p in d.rglob("*") if p.is_file()}
 env=os.environ.copy();env.update(TEMP=str(scratch),TMP=str(scratch))
 r=subprocess.run([str(exe),str(d),str(python),str(scratch),sha(python),sha(pip)],cwd=root,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=60)
 after={str(p.relative_to(d)):sha(p) for p in d.rglob("*") if p.is_file()}
 try:v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 expected="native_python_metadata_passed" if case in ("valid","marker-not-applicable") else "python_extended_environment_review" if case=="pth-rejected" else "unsupported_python_requirement" if case=="private-url-rejected" else "native_review"
 row={"case":case,"status":v.get("status"),"exit":r.returncode,"source_unchanged":before==after,"pass":v.get("status")==expected and before==after and (r.returncode==0)==(case in ("valid","marker-not-applicable"))}
 results.append(row);print(json.dumps(row),flush=True)
(base/"summary.json").write_text(json.dumps(results,indent=2),encoding="utf8")
print("Evidence:",base)
if not all(r["pass"] for r in results):raise SystemExit(1)
