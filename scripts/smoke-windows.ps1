param([string]$Executable = 'target\debug\devunison-desktop.exe')
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$exe = (Resolve-Path $Executable).Path
$root = (Get-Location).Path
$data = Join-Path $root ('.dev-cache\smoke-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $data | Out-Null
$previous = $env:DEVUNISON_DATA_DIR
try {
    $env:DEVUNISON_DATA_DIR=$data
    $p=Start-Process -FilePath $exe -ArgumentList '--smoke-test' -PassThru
    try {
        if (-not $p.WaitForExit(60000)) { throw 'Native WebView smoke timed out' }
        if ($p.ExitCode -ne 0) { throw "Native WebView smoke failed: $($p.ExitCode)" }
        $reportPath=Join-Path $data 'smoke-result.json'
        if (!(Test-Path $reportPath)) { throw 'No smoke evidence produced' }
        $report=Get-Content $reportPath -Raw | ConvertFrom-Json
        if (!$report.passed -or $report.schema_version -ne 2 -or $report.platform -ne 'windows') { throw 'Unexpected smoke result' }
        $report | ConvertTo-Json -Depth 5
        Write-Output "Smoke report: $reportPath"
    } finally { if (!$p.HasExited) { $p.Kill(); $p.WaitForExit() } }
} finally { $env:DEVUNISON_DATA_DIR=$previous }
