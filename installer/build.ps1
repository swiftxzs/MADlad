# Builds the release exe and packs it into dist\openmad-rs-<version>-x64.msi.
# Needs the WiX v5 tool: dotnet tool install --global wix --version 5.0.2
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"').Matches[0].Groups[1].Value

$prevEap = $ErrorActionPreference
$ErrorActionPreference = 'Continue'   # cargo reports progress on stderr
cargo build --release
$buildCode = $LASTEXITCODE
$ErrorActionPreference = $prevEap
if ($buildCode -ne 0) { throw 'cargo build failed' }

wix build installer\openmad-rs.wxs -arch x64 -d "Version=$version" -pdbtype none -o "dist\openmad-rs-$version-x64.msi"
if ($LASTEXITCODE -ne 0) { throw 'wix build failed' }
