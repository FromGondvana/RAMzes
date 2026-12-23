$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
Push-Location frontend
try {
    npm.cmd ci --no-audit --no-fund
    if ($LASTEXITCODE) { throw 'npm ci failed' }
    npm.cmd run build
    if ($LASTEXITCODE) { throw 'frontend failed' }
} finally { Pop-Location }
go run ./cmd/resources
if ($LASTEXITCODE) { throw "icon generation failed" }
$env:GOOS = 'windows'
$env:GOARCH = 'amd64'
$env:CGO_ENABLED = '0'
go build -buildvcs=false -trimpath -ldflags="-s -w" -o dist/ramzes-cli.exe ./cmd/kos
if ($LASTEXITCODE) { throw 'CLI failed' }
go build -buildvcs=false -trimpath -tags desktop,production,wv2runtime.error -ldflags="-s -w -H windowsgui" -o dist/RAMzes-Tool.exe .
if ($LASTEXITCODE) { throw 'desktop failed' }
