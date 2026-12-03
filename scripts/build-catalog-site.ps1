param([switch]$Live)
$ErrorActionPreference='Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$root=(Get-Location).Path
$env:CARGO_HOME=Join-Path $root '.dev-cache\cargo'
$env:CARGO_TARGET_DIR=Join-Path $root 'target'
$env:TEMP=Join-Path $root '.dev-cache\tmp';$env:TMP=$env:TEMP
$out=Join-Path $root '.dev-cache\website'
New-Item -ItemType Directory -Force $out,$env:CARGO_HOME,$env:TEMP|Out-Null
$metadata=Join-Path $root '.dev-cache\website-metadata'
$argList=@('run','--locked','-p','devunison-catalog','--bin','catalog-export','--',$metadata)
if($Live){$argList+='--live'}
& cargo @argList
if($LASTEXITCODE -ne 0){throw 'Metadata export failed'}
Copy-Item website\index.html,website\catalog.css,website\catalog.js $out
Copy-Item (Join-Path $metadata 'catalog-v1.json'),(Join-Path $metadata 'releases-v1.json') $out
Write-Output "Static website preview: $out (serve via local HTTP; no deployment)"
