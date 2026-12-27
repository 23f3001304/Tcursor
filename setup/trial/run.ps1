# Installs, updates, repairs and removes a stand-in product, "TCursorTrial", on this computer, with
# the code of the real setup. Nothing of it stays, and the TCursor that is installed is not touched.
#   pwsh setup/trial/run.ps1 [folder for the installers]
# It needs what the last real build left (setup/build.ps1): the installer script and NSIS.
param([string]$Out = "$env:TEMP\TCursorTrial")
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true
$crate = Join-Path (Split-Path -Parent $PSScriptRoot) "src-tauri"

$env:TCURSOR_SETUP_PRODUCT = "TCursorTrial"
$env:TCURSOR_SETUP_BINARY = "tcursor-trial.exe"
$env:TCURSOR_SETUP_BUNDLE_ID = "com.coehe.tcursor.trial"
$env:TCURSOR_INSTALL_BYTES = [string](12 * 1MB)
$env:TCURSOR_TRIAL_DIR = $Out
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Push-Location $crate
try {
  $env:TCURSOR_SETUP_PAYLOAD = "none"
  cargo build --offline
  $target = (cargo metadata --format-version 1 --no-deps --offline | ConvertFrom-Json).target_directory
  Copy-Item "$target\debug\tcursor-setup.exe" "$Out\remover.exe" -Force
  node "$PSScriptRoot\make.mjs" $Out "$Out\remover.exe"
  $env:TCURSOR_SETUP_PAYLOAD = "$Out\trial-0.2.0.exe"
  cargo test --offline trial -- --ignored --nocapture
} finally {
  Pop-Location
  Remove-Item Env:TCURSOR_SETUP_*, Env:TCURSOR_INSTALL_BYTES, Env:TCURSOR_TRIAL_DIR
}
