#!/bin/sh
set -eu
(cd frontend && npm run build)
go run ./cmd/resources
export GOOS=windows GOARCH=amd64 CGO_ENABLED=0
go build -buildvcs=false -trimpath -ldflags="-s -w" -o dist/ramzes-cli.exe ./cmd/kos
go build -buildvcs=false -trimpath -tags desktop,production,wv2runtime.error -ldflags="-s -w -H windowsgui" -o dist/RAMzes-Tool.exe .
