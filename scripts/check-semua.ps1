$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

Write-Host '== cargo fmt --all -- --check =='
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo test -p botsmith-uji =='
cargo test -p botsmith-uji
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo test -p botsmith-mcp =='
cargo test -p botsmith-mcp
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo check bot-pertama =='
cargo check -p bot-pertama --no-default-features --features dasar
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo check bot-jaga-grup (dasar,jaga-grup) =='
cargo check -p bot-jaga-grup --no-default-features --features dasar,jaga-grup
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo check bot-jaga-grup (jaga-grup) =='
cargo check -p bot-jaga-grup --no-default-features --features jaga-grup
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host '== cargo audit --deny warnings =='
cargo audit --deny warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host 'Semua pemeriksaan lulus.'
