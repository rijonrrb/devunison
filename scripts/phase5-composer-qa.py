import pathlib,subprocess,os,json,hashlib,uuid,argparse
parser=argparse.ArgumentParser(description="Synthetic offline Composer validation QA; use trusted PHP and PHAR only.")
parser.add_argument("--php",required=True,type=pathlib.Path)
parser.add_argument("--composer-phar",required=True,type=pathlib.Path)
args=parser.parse_args()
root=pathlib.Path.cwd();base=root/".dev-cache"/("composer-native-qa-"+uuid.uuid4().hex);base.mkdir();scratch=base/"scratch";scratch.mkdir()
php=args.php.resolve(strict=True);phar=args.composer_phar.resolve(strict=True);exe=root/"target/debug/dependency-composer.exe"
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def call(args,cwd):
 env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH","COMSPEC")}
 env.update(TEMP=str(scratch),TMP=str(scratch),USERPROFILE=str(base),HOME=str(base),APPDATA=str(base),LOCALAPPDATA=str(base),COMPOSER_HOME=str(base/"home"),COMPOSER_CACHE_DIR=str(base/"cache"),COMPOSER_DISABLE_NETWORK="1")
 return subprocess.run([str(x) for x in args],cwd=cwd,env=env,capture_output=True,text=True,encoding="utf8",errors="replace",timeout=60)
results=[]
for case in ("valid","stale","platform","external-repository","platform-override"):
 d=base/case;d.mkdir()
 m={"name":"devunison/fixture","description":"Native QA fixture","license":"MIT","require":{"php":">=999.0" if case=="platform" else ">=8.0","ext-json":"*"},"repositories":[{"packagist.org":False}],"scripts":{"post-update-cmd":"@php -r \"exit(99);\""}}
 def save(): (d/"composer.json").write_text(json.dumps(m,separators=(",",":")),encoding="utf8")
 save()
 # Test-only fixture generation; no payloads; deliberately create incompatible lock to test rejection.
 r=call([php,phar,"--no-plugins","--no-scripts","--no-interaction","update","--no-install","--no-audit","--ignore-platform-reqs"],d)
 if r.returncode: raise RuntimeError(r.stderr[-1000:])
 if case=="stale":m["require"]["php"]=">=8.1";save()
 if case=="external-repository":m["repositories"]=[{"type":"path","url":"../secret"}];save()
 if case=="platform-override":m["config"]={"platform":{"php":"999.0"}};save()
 before={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 r=call([exe,d,php,phar,scratch,sha(php),sha(phar)],root)
 after={p.name:sha(p) for p in d.iterdir() if p.is_file()}
 try: v=json.loads(r.stdout)
 except ValueError:v={"status":r.stderr.strip()}
 expected={"valid":"native_composer_validation_passed","stale":"native_review","platform":"native_review","external-repository":"unsupported_composer_metadata","platform-override":"unsupported_composer_config"}[case]
 result={"case":case,"status":v.get("status"),"exit":r.returncode,"source_unchanged":before==after,"pass":v.get("status")==expected and before==after and (r.returncode==0)==(case=="valid"),"explanation":v.get("explanation")}
 results.append(result);print(json.dumps(result),flush=True)
(base/"summary.json").write_text(json.dumps(results,indent=2),encoding="utf8")
print("Evidence:",base)
if not all(r["pass"] for r in results):raise SystemExit(1)
