param(
    [string]$Ref = "feat/rust-termux-engine",
    [string]$SourceDir = (Join-Path $HOME ".local\src\r3c0n-tool"),
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\r3c0n")
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

if ($Ref -notmatch '^[A-Za-z0-9._/-]+$' -or $Ref.StartsWith("-")) {
    throw "Ref contains unsupported characters."
}

foreach ($tool in @("git", "cargo", "curl.exe")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Missing required tool: $tool. Install Git for Windows, Rust via rustup, and ensure curl.exe is on PATH."
    }
}

if (Test-Path $SourceDir) {
    if (-not (Test-Path (Join-Path $SourceDir ".git"))) {
        throw "Refusing to use a non-Git source directory: $SourceDir"
    }
    $status = git -C $SourceDir status --porcelain
    if ($LASTEXITCODE -ne 0) { throw "Could not inspect source checkout." }
    if ($status) { throw "Source checkout has local changes. Commit or back them up before updating." }

    git -C $SourceDir fetch --depth 1 origin $Ref
    if ($LASTEXITCODE -ne 0) { throw "Git fetch failed." }
    git -C $SourceDir checkout --detach FETCH_HEAD
    if ($LASTEXITCODE -ne 0) { throw "Git checkout failed." }
}
else {
    $parent = Split-Path -Parent $SourceDir
    New-Item -ItemType Directory -Force -Path $parent | Out-Null
    git clone --depth 1 --single-branch --branch $Ref https://github.com/j4s3ph4/r3c0n-tool.git $SourceDir
    if ($LASTEXITCODE -ne 0) { throw "Git clone failed." }
}

Push-Location $SourceDir
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed." }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Force (Join-Path $SourceDir "target\release\r3c0n.exe") (Join-Path $InstallDir "r3c0n.exe")
}
finally {
    Pop-Location
}

Write-Host ""
Write-Host "R3C0N-TOOL installed to: $InstallDir\r3c0n.exe"
Write-Host "Build ref: $Ref"
Write-Host "No background service, telemetry, or automatic update task is installed."
Write-Host "Add the install directory to your user PATH to run 'r3c0n' from any terminal."
