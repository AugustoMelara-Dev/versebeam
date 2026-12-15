# Corre Versebeam de verdad en esta máquina, con la GPU, y deja fotos de sus
# propias ventanas en salida/en_vivo: panel, F5, jn316 + Enter, transición, Esc, ↓.
# La app se maneja sola (VERSEBEAM_DEMO): no se mandan teclas al sistema ni se
# fotografía el escritorio. Durante unos segundos la proyección tapa la pantalla.
# Uso: pwsh -NoProfile -File scripts/en_vivo.ps1 [-Fondo tiny-skia]
param([string]$Fondo = '')
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
$salida = Join-Path $raiz 'salida/en_vivo'
Remove-Item $salida -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $salida | Out-Null
$env:VERSEBEAM_DEMO = $salida
if ($Fondo) { $env:ICED_BACKEND = $Fondo }
$reloj = [System.Diagnostics.Stopwatch]::StartNew()
$p = Start-Process -FilePath (Join-Path $raiz 'target/release/versebeam.exe') -PassThru
if (-not $p.WaitForExit(60000)) { Stop-Process -Id $p.Id -Force; throw 'La demostración no terminó en 60 s.' }
Remove-Item Env:VERSEBEAM_DEMO, Env:ICED_BACKEND -ErrorAction SilentlyContinue
$arranque = Get-Content (Join-Path $salida 'arranque.txt') -ErrorAction SilentlyContinue
"Demostración terminada en $($reloj.ElapsedMilliseconds) ms (código $($p.ExitCode)). Panel abierto a los $arranque ms."
Get-ChildItem $salida -Filter *.png | ForEach-Object { $_.Name }
