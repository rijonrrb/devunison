param([string]$Executable='target\debug\hardware-scan.exe',[int]$Runs=3)
$ErrorActionPreference='Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
if($Runs -lt 1 -or $Runs -gt 5){throw 'Runs must be 1 to 5'}
$exe=(Resolve-Path $Executable).Path
$reports=@()
for($i=0;$i -lt $Runs;$i++){
  $raw=& $exe
  if($LASTEXITCODE -ne 0){throw 'Hardware scan failed'}
  $reports+=@(($raw -join [Environment]::NewLine)|ConvertFrom-Json)
}
$h=$reports[-1]
$checks=[Collections.Generic.List[object]]::new()
function Check([string]$name,[bool]$condition){$checks.Add([pscustomobject]@{name=$name;status=$(if($condition){'pass'}else{'fail'})})}
function Skip([string]$name){$checks.Add([pscustomobject]@{name=$name;status='unavailable'})}
$cpu=@(Get-CimInstance Win32_Processor)
$os=Get-CimInstance Win32_OperatingSystem
Check 'CPU core count' ($h.cpu.cores -eq ($cpu|Measure-Object NumberOfCores -Sum).Sum)
Check 'CPU thread count' ($h.cpu.threads -eq ($cpu|Measure-Object NumberOfLogicalProcessors -Sum).Sum)
Check 'OS build' ($h.os_build -eq [int]$os.BuildNumber)
if($h.installed_memory){
 try{$modules=@(Get-CimInstance Win32_PhysicalMemory);if($modules.Count -gt 0){Check 'Installed physical memory' ($h.installed_memory -eq ($modules|Measure-Object Capacity -Sum).Sum)}else{Skip 'Installed physical memory'}}catch{Skip 'Installed physical memory'}
}else{Skip 'Installed physical memory'}
Check 'OS-visible memory bounds' ($h.total_memory -gt 0 -and $h.available_memory -le $h.total_memory -and (!$h.installed_memory -or $h.total_memory -le $h.installed_memory))
$drives=@(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3')
Check 'Fixed volume enumeration' (@($h.volumes).Count -eq @($drives|Where-Object {$_.Size -gt 0}).Count)
foreach($d in $h.volumes){
 $native=[System.IO.DriveInfo]::new($d.id)
 Check "Volume $($d.id) capacity" ($d.total_bytes -eq $native.TotalSize)
 if($d.caller_verified){
   # Free space changes while other programs run. Compare within 256 MiB.
   Check "Volume $($d.id) caller available" ([Math]::Abs([double]$d.free_bytes-[double]$native.AvailableFreeSpace) -le 268435456)
 }else{Skip "Volume $($d.id) caller available"}
}
$hyper=(Get-CimInstance Win32_ComputerSystem).HypervisorPresent
Check 'Hypervisor state' ($h.hypervisor -eq $hyper)
$features=@(Get-CimInstance Win32_OptionalFeature -Filter "Name='VirtualMachinePlatform' OR Name='Microsoft-Windows-Subsystem-Linux'")
foreach($f in $features){
 if($f.InstallState -notin @(1,2,3)){continue}
 $detected=if($f.Name -eq 'VirtualMachinePlatform'){$h.vm_platform}else{$h.wsl_feature}
 Check "Feature $($f.Name)" ($null -ne $detected -and $detected -eq ($f.InstallState -eq 1))
}
$smi=Join-Path ([Environment]::SystemDirectory) 'nvidia-smi.exe'
if(Test-Path $smi){
 $rows=@(& $smi '--query-gpu=name,memory.total' '--format=csv,noheader,nounits')
 if($LASTEXITCODE -eq 0){
  foreach($line in $rows){
    $parts=$line.Split(',');if($parts.Count -ne 2){continue}
    $name=$parts[0].Trim();$mib=0L
    if(![long]::TryParse($parts[1].Trim(),[ref]$mib)){continue}
    $matches=@($h.gpus|Where-Object {$_.vendor -eq 4318 -and $_.name -eq $name})
    if($matches.Count -eq 1 -and $null -ne $matches[0].dedicated_bytes){
      # DXGI and NVML can differ because of driver-reserved memory.
      Check 'NVIDIA VRAM capacity within 10% of driver report' ([Math]::Abs([double]$matches[0].dedicated_bytes-$mib*1048576) -le [Math]::Max(134217728,$mib*1048576*0.1))
    }else{Skip 'NVIDIA VRAM capacity comparison'}
  }
 }else{Skip 'NVIDIA driver memory query'}
}else{Skip 'NVIDIA driver memory query'}
$result=[pscustomobject]@{scan_ms=@($reports|ForEach-Object {$_.scan_ms});checks=$checks;gpu_count=@($h.gpus).Count;d3d11_detected=@($h.gpus|Where-Object {$_.d3d11_feature_level}).Count;volume_count=@($h.volumes).Count;warning_count=@($h.warnings).Count}
$result|ConvertTo-Json -Depth 5
if(@($checks|Where-Object {$_.status -eq 'fail'}).Count -gt 0){throw 'Hardware comparison failed'}
