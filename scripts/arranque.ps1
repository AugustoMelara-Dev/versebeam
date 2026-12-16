# Mide 20 arranques reales de Versebeam: desde que arranca el proceso hasta
# que el panel ya se dibujó (la app saca una foto de su propia ventana, anota y
# sale). El tiempo se mide desde afuera, desde que se lanza el proceso hasta que
# aparece el archivo; incluye cargar el .exe.
# No toca el teclado ni fotografía el escritorio.
param([int]$Veces = 20, [int]$Limite = 1000)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
$exe = Join-Path $raiz 'target/release/versebeam.exe'
if (-not (Test-Path $exe)) { throw "Falta ${exe}: cargo build --release -p versebeam" }
$salida = Join-Path $raiz 'salida/arranque'
New-Item -ItemType Directory -Force $salida | Out-Null
$tiempos = @()
$internos = @()
for ($i = 1; $i -le $Veces; $i++) {
    $archivo = Join-Path $salida "arranque-$i.txt"
    Remove-Item $archivo -ErrorAction SilentlyContinue
    $env:VERSEBEAM_ARRANQUE = $archivo
    $reloj = [System.Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process $exe -PassThru
    while (-not (Test-Path $archivo) -and $reloj.ElapsedMilliseconds -lt 30000) { Start-Sleep -Milliseconds 2 }
    $ms = $reloj.ElapsedMilliseconds
    if (-not $p.WaitForExit(30000)) { $p.Kill(); throw "El arranque $i no terminó en 30 s." }
    Remove-Item Env:VERSEBEAM_ARRANQUE
    if (-not (Test-Path $archivo)) { throw "El arranque $i no anotó su tiempo." }
    $tiempos += [int]$ms
    $lineas = Get-Content $archivo
    $internos += [int]$lineas[0]
    if ($i -le 3) { Write-Output "  ${i}: $($lineas[1])" }
}
$orden = $tiempos | Sort-Object
$p50 = $orden[[math]::Floor(($orden.Count - 1) / 2)]
$max = $orden[-1]
$linea = "arranque: $Veces arranques, p50 $p50 ms, máximo $max ms (desde afuera: $($tiempos -join ', '); dentro de la app: $($internos -join ', '))"
Write-Output $linea
Set-Content (Join-Path $salida 'resumen.txt') $linea
if ($max -ge $Limite) { Write-Output "FALLA: un arranque pasó de $Limite ms."; exit 1 }
