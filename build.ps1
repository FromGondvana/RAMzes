$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
Push-Location frontend
try {
    npm.cmd ci --no-audit --no-fund
    if ($LASTEXITCODE) { throw 'npm ci failed' }
    npm.cmd run build
    if ($LASTEXITCODE) { throw 'frontend failed' }
} finally { Pop-Location }
$target = 'x86_64-pc-windows-msvc'
cargo build --locked --release --target $target --bins
if ($LASTEXITCODE) { throw 'Rust build failed' }
$dir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$out = Join-Path $dir "$target/release"
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item "$out/RAMzes.exe","$out/ramzes-cli.exe" -Destination dist
