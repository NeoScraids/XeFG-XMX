# XeFG XMX: installs or removes the mod. Works with Windows PowerShell 5.1. No file of VODKA or Intel is changed.
param([string]$Vodka, [switch]$Quitar, [switch]$SinPausa)
$ErrorActionPreference = 'Stop'
function Say($es, $en) { Write-Host $es; Write-Host "  $en" -ForegroundColor DarkGray }
try {
    if (-not $Vodka) {
        foreach ($d in (Split-Path $PSScriptRoot), (Join-Path $env:LOCALAPPDATA 'VODKA')) {
            if (Test-Path -LiteralPath (Join-Path $d 'vodka.exe')) { $Vodka = $d; break }
        }
        $shown = if ($Vodka) { " [$Vodka]" } else { '' }
        $typed = Read-Host "Carpeta de VODKA o vodka-rdna / VODKA folder$shown"
        if ($typed) { $Vodka = $typed.Trim().Trim('"') }
    }
    if (-not $Vodka -or -not (Test-Path -LiteralPath (Join-Path $Vodka 'vodka.exe'))) { throw 'No hay vodka.exe en esa carpeta / no vodka.exe in that folder' }
    $core = (Resolve-Path -LiteralPath $Vodka).Path
    if (Get-Process vodka, vodka-znver5 -ErrorAction SilentlyContinue) { throw 'Cierra el juego primero / close the game first' }
    $mods = Join-Path $core 'mods'; $asi = Join-Path $mods 'XeFG-XMX.asi'; $data = Join-Path $mods 'XeFG-XMX'
    if ($Quitar) {
        if (Test-Path -LiteralPath $asi) { Remove-Item -LiteralPath $asi -Force }
        if (Test-Path -LiteralPath $data) { Remove-Item -LiteralPath $data -Recurse -Force }
        Say 'Mod quitado.' 'Mod removed.'
    } else {
        New-Item -ItemType Directory -Force $data | Out-Null
        Say 'Descargando los shaders del modelo (MFG-Unlocker v1.7.0, ~5 MB)...' "Downloading the model's shaders (MFG-Unlocker v1.7.0, ~5 MB)..."
        $cache = Join-Path ([IO.Path]::GetTempPath()) ('xefg-xmx-' + [guid]::NewGuid().ToString('N'))
        try { & (Join-Path $PSScriptRoot 'tools\GenerateXeFgPrograms.ps1') -Output (Join-Path $data 'xefg_mfg_programs') -Cache $cache | Out-Null }
        finally { if (Test-Path -LiteralPath $cache) { Remove-Item -LiteralPath $cache -Recurse -Force } }
        $fat = Join-Path $data 'xefg_mfg_programs\xefg_cuda_layers.fatbin'
        if (Test-Path -LiteralPath $fat) { Remove-Item -LiteralPath $fat -Force }   # NVIDIA only, not used
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'XeFG-XMX\xemfg_port.dll') -Destination $data -Force
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'XeFG-XMX.asi') -Destination $asi -Force
        Say "Instalado en $mods" "Installed in $mods"
        Say 'En VODKA elige XeSS como tipo de Frame generation, a 2x. En el juego: RePag = mas, AvPag = menos.' 'In VODKA choose XeSS as the Frame generation type, at 2x. In game: PageUp = more, PageDown = less.'
    }
    $code = 0
} catch { Write-Host "ERROR: $($_.Exception.Message)" -ForegroundColor Red; $code = 1 }
if (-not $SinPausa) { Read-Host 'Enter' | Out-Null }
exit $code
