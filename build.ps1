$ErrorActionPreference = 'Stop'; Set-Location $PSScriptRoot
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$env:RUSTFLAGS = "-C target-feature=+crt-static --remap-path-prefix=$HOME=~ --remap-path-prefix=$PSScriptRoot=."
cargo build --release --locked; if ($LASTEXITCODE) { throw 'cargo' }
cmd /c port\build.cmd; if ($LASTEXITCODE) { throw 'cl' }
$name = "XeFG-XMX-mod-$version"; $out = "dist\$name"
if (Test-Path dist) { Remove-Item dist -Recurse -Force }
New-Item -ItemType Directory "$out\XeFG-XMX", "$out\tools" | Out-Null
Copy-Item target\x86_64-pc-windows-msvc\release\XeFG_XMX.dll "$out\XeFG-XMX.asi"
Copy-Item port\build\xemfg_port.dll "$out\XeFG-XMX\"
Copy-Item tools\GenerateXeFgPrograms.ps1 "$out\tools\"
Copy-Item installer\*, README.md, LICENSE, NOTICE.md $out
Compress-Archive "$out\*" "dist\$name.zip"
$src = 'src', 'port', 'tools', 'installer', '.cargo', 'Cargo.toml', 'Cargo.lock', 'build.ps1', 'README.md', 'LICENSE', 'NOTICE.md', '.gitignore'
$tmp = "dist\$name-source"; New-Item -ItemType Directory $tmp | Out-Null
foreach ($s in $src) { Copy-Item $s $tmp -Recurse }
if (Test-Path "$tmp\port\build") { Remove-Item "$tmp\port\build" -Recurse -Force }
Compress-Archive "$tmp\*" "dist\$name-source.zip"; Remove-Item $tmp -Recurse -Force
$sha = [Security.Cryptography.SHA256]::Create()
Get-ChildItem dist\*.zip | ForEach-Object { "$([BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($_.FullName))).Replace('-', '').ToLower())  $($_.Name)" } | Set-Content -Encoding ascii dist\SHA256SUMS.txt; Get-Content dist\SHA256SUMS.txt
