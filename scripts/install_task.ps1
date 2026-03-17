param(
  [string]$TaskName = "PowerGuardMVP",
  [string]$ProjectRoot = (Get-Location).Path
)

$pythonExe = Join-Path $ProjectRoot ".venv\Scripts\python.exe"
$scriptArgs = "-m src.main --config .\\config\\config.yaml"

if (-not (Test-Path $pythonExe)) {
  Write-Host "python.exe not found in .venv. Create venv first."
  exit 1
}

$action = New-ScheduledTaskAction -Execute $pythonExe -Argument $scriptArgs -WorkingDirectory $ProjectRoot
$trigger = New-ScheduledTaskTrigger -AtLogOn
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -StartWhenAvailable

Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force
Write-Host "Scheduled task '$TaskName' registered."
