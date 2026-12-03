# Explicit owner-operated integration QA; never run against an imported project.
param([string]$Node='C:\Program Files\nodejs\node.exe',[string]$Php='C:\xampp\php\php.exe',[string]$Composer='C:\ProgramData\ComposerSetup\bin\composer.phar',[string]$Python='C:\Python315\python.exe')
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$root=(Get-Location).Path
$base=Join-Path $root ('.dev-cache\phase5-manager-qa-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $base|Out-Null
$env:TEMP=$base;$env:TMP=$base;$env:HOME=$base;$env:USERPROFILE=$base;$env:APPDATA=$base;$env:LOCALAPPDATA=$base
$env:NODE_OPTIONS=$null;$env:PYTHONPATH=$null;$env:PYTHONHOME=$null;$env:COMPOSER_AUTH=$null
$env:COMPOSER_HOME=Join-Path $base 'composer-home';$env:COMPOSER_CACHE_DIR=Join-Path $base 'composer-cache';$env:COMPOSER_DISABLE_NETWORK='1'
$env:PIP_CONFIG_FILE='NUL';$env:PIP_DISABLE_PIP_VERSION_CHECK='1';$env:PIP_NO_INDEX='1';$env:PIP_CACHE_DIR=Join-Path $base 'pip-cache'
$rows=New-Object Collections.Generic.List[object]
function Save($dir,$name,$json){[IO.File]::WriteAllText((Join-Path $dir $name),$json,(New-Object Text.UTF8Encoding($false)))}
function Native($exe,$argv,$dir,$name){
 $out=Join-Path $base ($name+'.stdout.txt');$err=Join-Path $base ($name+'.stderr.txt')
 # Inputs here are only developer-owned constant fixture paths/argv, no imported script.
 Push-Location $dir
 try{$ErrorActionPreference='Continue'; & $exe @argv 1>$out 2>$err;$code=$LASTEXITCODE;return $code}
 finally{Pop-Location}
}
function Result($name,$status,$exit,$detail){$rows.Add([pscustomobject]@{case=$name;status=$status;exit=$exit;detail=$detail})}
if(Test-Path -LiteralPath $Node){
 $cli=Join-Path (Split-Path $Node -Parent) 'node_modules\npm\bin\npm-cli.js'
 if(Test-Path -LiteralPath $cli){
  $w=Join-Path $base 'npm-workspace';New-Item -ItemType Directory -Force (Join-Path $w 'packages\a'),(Join-Path $w 'packages\b')|Out-Null
  Save $w 'package.json' '{"name":"devunison-fixture","version":"1.0.0","private":true,"workspaces":["packages/*"],"scripts":{"postinstall":"node -e \"throw new Error(99)\""}}'
  Save (Join-Path $w 'packages\a') 'package.json' '{"name":"du-fixture-a","version":"1.0.0","peerDependencies":{"du-fixture-b":"^1.0.0"}}'
  Save (Join-Path $w 'packages\b') 'package.json' '{"name":"du-fixture-b","version":"1.2.0"}'
  Save $base 'npm-user.ini' '';Save $base 'npm-global.ini' ''
  $opts=@('--offline','--ignore-scripts','--no-audit','--no-fund','--no-bin-links','--cache',(Join-Path $base 'npm-cache'),'--userconfig',(Join-Path $base 'npm-user.ini'),'--globalconfig',(Join-Path $base 'npm-global.ini'))
  $c=Native $Node (@($cli,'install','--package-lock-only')+$opts) $w 'npm-workspace-generate'
  Result 'npm_workspace_lock_generation' $(if($c -eq 0){'pass'}else{'review'}) $c 'Owned workspace only; local linked packages and peer constraint.'
  if($c -eq 0){
   $before=(Get-FileHash (Join-Path $w 'package-lock.json')).Hash
   $c=Native $Node (@($cli,'ci','--dry-run')+$opts) $w 'npm-workspace-locked'
   $after=(Get-FileHash (Join-Path $w 'package-lock.json')).Hash
   Result 'npm_workspace_locked_dry_run' $(if($c -eq 0 -and $before -eq $after){'pass'}else{'review'}) $c ('Lock unchanged: '+($before -eq $after))
   Save (Join-Path $w 'packages\a') 'package.json' '{"name":"du-fixture-a","version":"1.0.0","peerDependencies":{"du-fixture-b":"^99.0.0"}}'
   $c=Native $Node (@($cli,'ci','--dry-run')+$opts) $w 'npm-workspace-peer-conflict'
   Result 'npm_workspace_peer_conflict' $(if($c -ne 0 -and (Get-Content (Join-Path $base 'npm-workspace-peer-conflict.stderr.txt') -Raw) -match 'peer du-fixture-b'){'expected_rejection'}else{'review'}) $c 'Impossible peer constraint with offline cache miss; peer warning observed.'
  }
 }
}
if((Test-Path -LiteralPath $Php) -and (Test-Path -LiteralPath $Composer)){
 $w=Join-Path $base 'composer';New-Item -ItemType Directory $w|Out-Null
 Save $w 'composer.json' '{"name":"devunison/fixture","description":"Local test fixture","license":"MIT","require":{"php":">=8.0","ext-json":"*"},"repositories":[{"packagist.org":false}],"scripts":{"post-update-cmd":"@php -r \"exit(99);\""}}'
 $opts=@('--no-plugins','--no-scripts','--no-interaction','--no-ansi')
 $c=Native $Php (@($Composer,'update','--no-install','--no-audit')+$opts) $w 'composer-lock'
 Result 'composer_lock_generation' $(if($c -eq 0){'pass'}else{'review'}) $c 'No registry dependencies, no network, no plugins/scripts, no install.'
 if($c -eq 0){
  $before=(Get-FileHash (Join-Path $w 'composer.lock')).Hash
  $c=Native $Php (@($Composer,'check-platform-reqs','--lock')+$opts) $w 'composer-platform'
  $after=(Get-FileHash (Join-Path $w 'composer.lock')).Hash
  Result 'composer_platform_valid' $(if($c -eq 0 -and $before -eq $after){'pass'}else{'review'}) $c ('Lock unchanged: '+($before -eq $after))
  # Deliberately impossible requirement only in owned fixture; do not ignore platform checks.
  $l=[IO.File]::ReadAllText((Join-Path $w 'composer.lock')).Replace('">=8.0"','">=999.0"')
  Save $w 'composer.lock' $l
  $m=[IO.File]::ReadAllText((Join-Path $w 'composer.json')).Replace('">=8.0"','">=999.0"')
  Save $w 'composer.json' $m
  $c=Native $Php (@($Composer,'check-platform-reqs','--lock')+$opts) $w 'composer-platform-conflict'
  Result 'composer_platform_conflict' $(if($c -ne 0 -and (Get-Content (Join-Path $base 'composer-platform-conflict.stdout.txt') -Raw) -match '999.*failed'){'expected_rejection'}else{'review'}) $c 'Impossible PHP minimum in disposable manifest/lock fixture.'
 }
}else{Result 'composer' 'unavailable' -1 'Known PHP or Composer PHAR not installed at supplied paths.'}
if(Test-Path -LiteralPath $Python){
 $w=Join-Path $base 'python';New-Item -ItemType Directory -Force (Join-Path $w 'wheels')|Out-Null
 $maker=@'
import zipfile,pathlib
root=pathlib.Path("wheels")
def make(name,version,requires=None):
    dist=name+"-"+version+".dist-info"
    meta="Metadata-Version: 2.1\nName: "+name+"\nVersion: "+version+"\n"
    if requires: meta+="Requires-Dist: "+requires+"\n"
    wheel="Wheel-Version: 1.0\nGenerator: devunison-qa\nRoot-Is-Purelib: true\nTag: py3-none-any\n"
    with zipfile.ZipFile(root/(name+"-"+version+"-py3-none-any.whl"),"w") as z:
        files={dist+"/METADATA":meta,dist+"/WHEEL":wheel}
        for p,c in files.items():z.writestr(p,c)
        z.writestr(dist+"/RECORD","\n".join(p+",," for p in list(files)+[dist+"/RECORD"])+"\n")
make("du_fixture_dep","1.2.0");make("du_fixture_dep","2.0.0")
make("du_fixture_root","1.0.0","du-fixture-dep>=1,<2")
make("du_fixture_bad","1.0.0","du-fixture-dep>=99")
'@
 Save $w 'create_fixture.py' $maker
 $c=Native $Python @('-I','-S','-B',(Join-Path $w 'create_fixture.py')) $w 'python-create'
 if($c -eq 0){
  $opts=@('-I','-B','-m','pip','install','--dry-run','--ignore-installed','--no-index','--only-binary=:all:','--find-links',(Join-Path $w 'wheels'),'--disable-pip-version-check')
  $report=Join-Path $w 'report.json'
  $c=Native $Python ($opts+@('--report',$report,'du-fixture-root')) $w 'python-resolver-valid'
  $selected=$null
  if($c -eq 0 -and (Test-Path $report)){$selected=((Get-Content $report -Raw|ConvertFrom-Json).install|?{$_.metadata.name -eq 'du_fixture_dep'}|Select -First 1).metadata.version}
  Result 'pip_offline_resolver' $(if($c -eq 0 -and $selected -eq '1.2.0'){'pass'}else{'review'}) $c ('Selected dependency: '+$selected)
  $c=Native $Python ($opts+@('du-fixture-bad')) $w 'python-resolver-conflict'
  Result 'pip_offline_conflict' $(if($c -ne 0 -and (Get-Content (Join-Path $base 'python-resolver-conflict.stderr.txt') -Raw) -match 'No matching distribution'){'expected_rejection'}else{'review'}) $c 'No matching local wheel for impossible constraint.'
 }
}
$rows|ConvertTo-Json -Depth 4
Save $base 'summary.json' ($rows|ConvertTo-Json -Depth 4)
