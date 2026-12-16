# Saca las referencias de refs/ desde diseno/referencia-2.html con Chrome sin ventana.
# Termina en 1 si falta alguna. Uso: pwsh -NoProfile -File scripts/refs.ps1
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
$chrome = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
$perfil = Join-Path ([IO.Path]::GetTempPath()) 'versebeam-refs-chrome'
$pagina = 'file:///' + ((Join-Path $raiz 'diseno/referencia-2.html') -replace '\\', '/')
$dir = Join-Path $raiz 'refs'
Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $dir | Out-Null
$vistas = @()
foreach ($t in 'oscuro', 'claro') {
    foreach ($r in '1920x1080', '1366x768', '1024x768') {
        foreach ($v in 'jn316', 'jn1135', 'ap147') { $vistas += , @("proyeccion-$t-$r-$v", $r) }
    }
    $vistas += , @("portada-$t-1920x1080", '1920x1080')
    $vistas += , @("portada-$t-1024x768", '1024x768')
}
$vistas += , @('panel-1366x768', '1366x768')
$vistas += , @('icono-512', '512x512')
foreach ($v in $vistas) {
    $salida = Join-Path $dir "$($v[0]).png"
    $w, $h = $v[1] -split 'x'
    Start-Process -FilePath $chrome -Wait -ArgumentList @('--headless=new', '--disable-gpu', '--hide-scrollbars',
        '--force-device-scale-factor=1', "--user-data-dir=$perfil", '--virtual-time-budget=5000',
        "--window-size=$w,$h", "--screenshot=$salida", "$pagina#$($v[0])")
    if (-not (Test-Path $salida)) { Write-Host "Falta $($v[0])"; exit 1 }
}
Write-Host "$($vistas.Count) referencias en refs/"
exit 0
