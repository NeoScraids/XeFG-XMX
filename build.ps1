$ErrorActionPreference = 'Stop'; Set-Location $PSScriptRoot
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$env:RUSTFLAGS = "-C target-feature=+crt-static --remap-path-prefix=$HOME=~ --remap-path-prefix=$PSScriptRoot=."
cargo build --release --locked; if ($LASTEXITCODE) { throw 'cargo' }
if (Test-Path dist) { Get-ChildItem dist -File | Remove-Item -Force }   # the mod's own folder stays
New-Item -ItemType Directory -Force dist\src | Out-Null
Copy-Item target\x86_64-pc-windows-msvc\release\XeFG_XMX.dll dist\XeFG-XMX.asi
Compress-Archive dist\XeFG-XMX.asi, README.md, LICENSE, NOTICE.md "dist\XeFG-XMX-$version.zip"
foreach ($s in 'src', 'port', '.cargo', 'Cargo.toml', 'Cargo.lock', 'build.rs', 'build.ps1', 'README.md', 'LICENSE', 'NOTICE.md', '.gitignore') { Copy-Item $s dist\src -Recurse }
Compress-Archive dist\src\* "dist\XeFG-XMX-$version-source.zip"; Remove-Item dist\src -Recurse -Force
$sha = [Security.Cryptography.SHA256]::Create()
Get-ChildItem dist -File | ForEach-Object { "$([BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($_.FullName))).Replace('-', '').ToLower())  $($_.Name)" } | Set-Content -Encoding ascii SHA256SUMS.tmp
Move-Item SHA256SUMS.tmp dist\SHA256SUMS.txt; Get-Content dist\SHA256SUMS.txt
