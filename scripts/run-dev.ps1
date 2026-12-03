# Start from repository root or invoke this script from any location.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$root = (Get-Location).Path
$cache = Join-Path $root '.dev-cache'
New-Item -ItemType Directory -Force (Join-Path $cache 'cargo'),(Join-Path $cache 'npm'),(Join-Path $cache 'tmp'),(Join-Path $cache 'app-data') | Out-Null
$env:CARGO_HOME=Join-Path $cache 'cargo'
$env:CARGO_TARGET_DIR=Join-Path $root 'target'
$env:TEMP=Join-Path $cache 'tmp'; $env:TMP=$env:TEMP
$env:npm_config_cache=Join-Path $cache 'npm'
$env:DEVUNISON_DATA_DIR=Join-Path $cache 'app-data'
$env:WEBVIEW2_USER_DATA_FOLDER=Join-Path $cache 'webview-dev'
npm.cmd ci --ignore-scripts --no-audit --no-fund
if ($LASTEXITCODE -ne 0) { throw 'Frontend install failed' }
npm.cmd run build
if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed' }
cargo run --locked -p devunison-desktop
if ($LASTEXITCODE -ne 0) { throw 'Desktop process failed' }
