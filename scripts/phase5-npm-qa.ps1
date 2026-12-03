# Reproducible native npm verifier QA. Run only with a trusted Node/npm installation.
param([Parameter(Mandatory=$true)][string]$Node,[string]$Probe='target\debug\dependency-probe.exe',[string]$Resolver='target\debug\dependency-resolve.exe')
$ErrorActionPreference='Stop'
if(Test-Path Variable:PSNativeCommandUseErrorActionPreference){$PSNativeCommandUseErrorActionPreference=$false}
Set-Location (Split-Path -Parent $PSScriptRoot)
$root=(Get-Location).Path
$Node=(Resolve-Path -LiteralPath $Node).Path
$Probe=(Resolve-Path -LiteralPath $Probe).Path
$Resolver=(Resolve-Path -LiteralPath $Resolver).Path
$base=Join-Path $root ('.dev-cache\npm-native-qa-'+[guid]::NewGuid().ToString('N'))
$scratch=Join-Path $base 'scratch'
New-Item -ItemType Directory -Force $scratch|Out-Null
$env:TEMP=$scratch;$env:TMP=$scratch
$sha=(Get-FileHash -LiteralPath $Node -Algorithm SHA256).Hash
function Save($dir,$name,$body){[IO.File]::WriteAllText((Join-Path $dir $name),$body,(New-Object Text.UTF8Encoding($false)))}
$r=& $Probe node $Node clean $scratch $sha
if($LASTEXITCODE -ne 0){throw 'Trusted Node runtime probe failed'}
$probeResult=$r|ConvertFrom-Json
if($probeResult.status -ne 'verified' -or !$probeResult.version){throw 'Missing runtime evidence'}
$results=@([pscustomobject]@{case='node_runtime_probe';status='pass';version=$probeResult.version})
foreach($case in @('valid','stale','manager-pin','workspace','workspace-stale')){
 $dir=Join-Path $base $case;New-Item -ItemType Directory $dir|Out-Null
 $m='{"name":"du-native-qa","version":"1.0.0","dependencies":{"react":"19.3.1"},"scripts":{"postinstall":"node -e \"throw new Error(99)\""}}'
 $l='{"name":"du-native-qa","version":"1.0.0","lockfileVersion":3,"packages":{"":{"name":"du-native-qa","version":"1.0.0","dependencies":{"react":"19.3.1"}},"node_modules/react":{"version":"19.3.1","resolved":"https://registry.npmjs.org/react/-/react-19.3.1.tgz"}}}'
 $expected='native_dry_run_passed'
 if($case -eq 'stale'){$m=$m.Replace('19.3.1','18.2.0');$expected='native_review'}
 if($case -eq 'manager-pin'){$m=$m.Insert(1,'"packageManager":"npm@0.0.1",');$expected='manager_pin_mismatch'}
 if($case -like 'workspace*'){
  $m='{"name":"du-native-qa","version":"1.0.0","private":true,"workspaces":["packages/*"],"scripts":{"postinstall":"node -e \"throw new Error(99)\""}}'
  New-Item -ItemType Directory -Force (Join-Path $dir 'packages\a'),(Join-Path $dir 'packages\b')|Out-Null
  $child='{"name":"du-native-a","version":"1.0.0","peerDependencies":{"du-native-b":"^1.0.0"}}'
  if($case -eq 'workspace-stale'){$child=$child.Replace('^1.0.0','^99.0.0');$expected='native_review'}
  Save (Join-Path $dir 'packages\a') 'package.json' $child
  Save (Join-Path $dir 'packages\b') 'package.json' '{"name":"du-native-b","version":"1.2.0"}'
  $l='{"name":"du-native-qa","version":"1.0.0","lockfileVersion":3,"packages":{"":{"name":"du-native-qa","version":"1.0.0","workspaces":["packages/*"]},"node_modules/du-native-a":{"resolved":"packages/a","link":true},"node_modules/du-native-b":{"resolved":"packages/b","link":true},"packages/a":{"name":"du-native-a","version":"1.0.0","peerDependencies":{"du-native-b":"^1.0.0"}},"packages/b":{"name":"du-native-b","version":"1.2.0"}}}'
 }
 Save $dir 'package.json' $m;Save $dir 'package-lock.json' $l
 $before=Get-ChildItem $dir -File -Recurse|Sort-Object FullName|ForEach-Object{(Get-FileHash -LiteralPath $_.FullName).Hash}
 $r=& $Resolver $dir $Node $scratch $sha;$exit=$LASTEXITCODE
 $v=$r|ConvertFrom-Json
 $after=Get-ChildItem $dir -File -Recurse|Sort-Object FullName|ForEach-Object{(Get-FileHash -LiteralPath $_.FullName).Hash}
 if(($before -join ',') -ne ($after -join ',') -or (Test-Path (Join-Path $dir 'node_modules'))){throw "Original fixture was modified: $case"}
 if($v.status -ne $expected -or ($expected -eq 'native_dry_run_passed' -and $exit -ne 0) -or ($expected -ne 'native_dry_run_passed' -and $exit -eq 0)){throw "Native case failed: $case expected $expected got $($v.status)"}
 $results+=[pscustomobject]@{case=$case;status=$v.status;manager_version=$v.manager_version;workspace_count=$v.workspace_count;elapsed_ms=$v.elapsed_ms;source_unchanged=$true}
}
$results|ConvertTo-Json -Depth 4
Save $base 'summary.json' ($results|ConvertTo-Json -Depth 4)

# Negative cases intentionally return nonzero; all assertions above must pass.
exit 0
