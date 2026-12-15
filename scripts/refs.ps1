# Regenera las capturas de referencia de refs/ desde diseno/propuestas.html
# (propuesta A) con Chrome sin ventana. Necesita internet para las fuentes de
# Google; la app no. Uso: pwsh -NoProfile -File scripts/refs.ps1
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
$chrome = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
$perfil = Join-Path ([IO.Path]::GetTempPath()) 'versebeam-refs-chrome'
$pagina = 'file:///' + ((Join-Path $raiz 'diseno/propuestas.html') -replace '\\', '/')
function Save-Ref([int]$w, [int]$h, [string]$hash, [string]$nombre) {
    $salida = Join-Path $raiz "refs/$nombre.png"
    Start-Process -FilePath $chrome -Wait -ArgumentList @('--headless=new', '--disable-gpu', '--hide-scrollbars',
        '--force-device-scale-factor=1', "--user-data-dir=$perfil", '--virtual-time-budget=8000',
        "--window-size=$w,$h", "--screenshot=$salida", "$pagina#$hash")
    if (-not (Test-Path $salida)) { throw "No se generó $nombre" }
}
foreach ($r in @(@(1920, 1080), @(1366, 768), @(1024, 768))) {
    foreach ($t in 'oscuro', 'claro') {
        Save-Ref $r[0] $r[1] "ref-$($r[0])-$($r[1])-$t-jn316" "proyeccion-$($r[0])x$($r[1])-$t"
    }
}
foreach ($t in 'oscuro', 'claro') { Save-Ref 1366 768 "ref-panel-$t" "panel-1366x768-$t" }
Write-Host 'Referencias listas en refs/'
