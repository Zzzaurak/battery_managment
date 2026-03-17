param(
  [string]$Config = ".\config\config.yaml"
)

if (-not (Test-Path ".\.venv\Scripts\Activate.ps1")) {
  Write-Host "Virtual env not found. Create it first: python -m venv .venv"
  exit 1
}

. .\.venv\Scripts\Activate.ps1
python -m src.main --config $Config
