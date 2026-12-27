# Build the branded "TCursor Setup" installer end to end.
#   1) Build the Setup app without a payload: that is the uninstaller, and hooks.nsh packs it into
#      the NSIS installer of step 2.
#   2) Build the app + NSIS installer (main project).
#   3) Stage that NSIS .exe so the Setup app can embed it.
#   4) Build the Setup app (plain cargo build - embeds the NSIS payload, bundles the static UI).
# Output: setup\dist\TCursorSetup.exe  (a single offline installer)
$ErrorActionPreference = "Stop"
$setup = $PSScriptRoot
$root  = Split-Path -Parent $setup

function Build-Setup {
  Push-Location "$setup\src-tauri"
  try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "The Setup app did not build." }
  } finally { Pop-Location }
}

$built  = "$setup\src-tauri\target\release\tcursor-setup.exe"

Write-Host "[1/4] Building the uninstaller..." -ForegroundColor Cyan
$env:TCURSOR_SETUP_PAYLOAD = "none"
try { Build-Setup } finally { Remove-Item Env:TCURSOR_SETUP_PAYLOAD }
Copy-Item $built "$root\src-tauri\installer\uninstall.exe" -Force

Write-Host "[2/4] Building app + NSIS installer..." -ForegroundColor Cyan
Push-Location $root
try {
  npm run tauri build
  if ($LASTEXITCODE -ne 0) { throw "The app did not build." }
} finally { Pop-Location }

Write-Host "[3/4] Staging NSIS payload..." -ForegroundColor Cyan
# The main crate's target dir is not the default: src-tauri\.cargo\config.toml moves it to a short
# path so whisper.cpp's Vulkan shader build stays under the Windows path limit. Ask cargo.
Push-Location "$root\src-tauri"
try { $target = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory } finally { Pop-Location }
$nsis = Get-ChildItem "$target\release\bundle\nsis\TCursor_*_x64-setup.exe" -ErrorAction SilentlyContinue |
  Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $nsis) { throw "NSIS installer not found - did step 2 succeed?" }
New-Item -ItemType Directory -Force -Path "$setup\src-tauri\assets" | Out-Null
Copy-Item $nsis.FullName "$setup\src-tauri\assets\nsis-setup.exe" -Force
Write-Host ("    payload: {0} ({1:N1} MB)" -f $nsis.Name, ($nsis.Length / 1MB))

# The Setup window measures the install by polling the destination folder, so it needs to know how
# many bytes to expect. build.rs reads that from the bundler's own ESTIMATEDSIZE in the generated
# NSIS script; this is the documented fallback for a tree where that staging folder was pruned.
$nsi = "$target\release\nsis\x64\installer.nsi"
if (Test-Path $nsi) {
  $kb = (Select-String -Path $nsi -Pattern '^\s*!define ESTIMATEDSIZE "(\d+)"').Matches[0].Groups[1].Value
  $env:TCURSOR_INSTALL_BYTES = [string]([int64]$kb * 1024)
  Write-Host ("    install size: {0:N0} MB" -f ([int64]$kb / 1KB))
} else {
  Write-Warning "installer.nsi not found; the Setup progress bar will fall back to timed pacing."
}

Write-Host "[4/4] Building TCursor Setup (embeds the payload)..." -ForegroundColor Cyan
Build-Setup
New-Item -ItemType Directory -Force -Path "$setup\dist" | Out-Null
Copy-Item $built "$setup\dist\TCursorSetup.exe" -Force
Write-Host ("Done -> setup\dist\TCursorSetup.exe ({0:N1} MB)" -f ((Get-Item "$setup\dist\TCursorSetup.exe").Length / 1MB)) -ForegroundColor Green
