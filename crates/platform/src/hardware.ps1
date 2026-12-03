$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$r=@{cpu=@();gpus=@();volumes=@();warnings=@()}
try{$os=Get-CimInstance -ClassName Win32_OperatingSystem -OperationTimeoutSec 4; $r.os_name=[string]$os.Caption; $r.os_build=[int]$os.BuildNumber;$r.workstation=($os.ProductType -eq 1)}catch{$r.warnings+= 'OS CIM query failed.'}
try{$r.cpu=@(Get-CimInstance -ClassName Win32_Processor -OperationTimeoutSec 4 | ForEach-Object {@{name=$_.Name;architecture=$_.Architecture;cores=$_.NumberOfCores;threads=$_.NumberOfLogicalProcessors;virtualization=$_.VirtualizationFirmwareEnabled;slat=$_.SecondLevelAddressTranslationExtensions}})}catch{$r.warnings+='CPU CIM query failed.'}
try{$r.hypervisor=(Get-CimInstance -ClassName Win32_ComputerSystem -OperationTimeoutSec 4).HypervisorPresent}catch{$r.warnings+='Hypervisor query failed.'}
try{$r.gpus=@(Get-CimInstance -ClassName Win32_VideoController -OperationTimeoutSec 4|ForEach-Object {@{name=$_.Name;driver=$_.DriverVersion}})}catch{$r.warnings+='Display driver query failed.'}
try{$r.volumes=@(Get-CimInstance -ClassName Win32_LogicalDisk -Filter 'DriveType=3' -OperationTimeoutSec 4|ForEach-Object {@{id=$_.DeviceID;total_bytes=$_.Size;free_bytes=$_.FreeSpace}})}catch{$r.warnings+='Volume query failed.'}
try{Get-CimInstance -ClassName Win32_OptionalFeature -Filter "Name='VirtualMachinePlatform' OR Name='Microsoft-Windows-Subsystem-Linux'" -OperationTimeoutSec 4|ForEach-Object {if($_.InstallState -in @(1,2,3)){if($_.Name -eq 'VirtualMachinePlatform'){$r.vm_platform=($_.InstallState -eq 1)}else{$r.wsl_feature=($_.InstallState -eq 1)}}}}catch{$r.warnings+='Optional feature query failed.'}
try{$pkg=Get-AppxPackage -Name 'MicrosoftCorporationII.WindowsSubsystemForLinux'|Sort-Object Version -Descending|Select-Object -First 1;if($pkg){$r.wsl_version=$pkg.Version.ToString()}}catch{$r.warnings+='WSL package version unavailable.'}
$r|ConvertTo-Json -Depth 6 -Compress
