# Instala el programa como lo haría una iglesia que ya tenía la 0.5.0, y lo usa:
# que conserve lo guardado, que proyecte, que suene, que pase un MP4, que se
# acuerde al volver a abrir y que se desinstale. Deja fotos en `fotos/`.
# Solo para una máquina de pruebas: toca %APPDATA%\Versebeam.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if (-not $env:CI) { throw 'Solo en la máquina de pruebas: borra e instala Versebeam.' }
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$instalada = Join-Path $env:LOCALAPPDATA 'Versebeam'
$exe = Join-Path $instalada 'current\versebeam.exe'
$datos = Join-Path $env:APPDATA 'Versebeam'
New-Item -ItemType Directory -Force fotos | Out-Null

function Foto($nombre) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $r = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $b = New-Object System.Drawing.Bitmap $r.Width, $r.Height
  try {
    [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($r.Location, [System.Drawing.Point]::Empty, $r.Size)
    $b.Save((Join-Path $PWD "fotos\$nombre.png"))
  } catch { Write-Host "sin foto de la pantalla: $_" }
}
function Instalar($setup) {
  $p = Start-Process $setup -ArgumentList '--silent' -PassThru
  if (-not $p.WaitForExit(240000)) { Foto 'instalador-trabado'; throw "$setup no terminó en cuatro minutos" }
  if ($p.ExitCode -ne 0) { throw "$setup terminó con $($p.ExitCode)" }
  Get-Process versebeam -ErrorAction SilentlyContinue | Stop-Process -Force
}
# Un programa de ventanas no hace esperar a la consola: se espera a propósito.
function Version {
  if (-not (Test-Path $exe)) { Get-ChildItem $instalada -Recurse -Depth 2 | Write-Host; throw "no está $exe" }
  Start-Process $exe -ArgumentList '--version' -Wait -RedirectStandardOutput version.tmp
  (Get-Content version.tmp -Raw -Encoding utf8).Trim()
}

Write-Host '== La 0.5.0, con sus canciones'
Invoke-WebRequest https://github.com/AugustoMelara-Dev/versebeam/releases/download/v0.5.0/Versebeam-win-Setup.exe -OutFile vieja.exe
Instalar .\vieja.exe
Write-Host "   $(Version)"
New-Item -ItemType Directory -Force $datos | Out-Null
[IO.File]::WriteAllText("$datos\preferencias.txt", '')
[IO.File]::WriteAllText("$datos\canciones.txt", "versebeam-canciones 1`n`ntitulo`tCancion de la 0.5`n`tUn renglon inventado`n`tpara la prueba`n")

Write-Host "== La $version encima"
Instalar .\publicar\Versebeam-win-Setup.exe
$v = Version
Write-Host "   $v"
if ($v -ne "Versebeam $version") { throw "quedó instalada «$v»" }

$descargas = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path
Copy-Item empaque\prueba.mp4 (Join-Path $descargas 'Informativo Misionero.mp4') -Force
(Get-Item (Join-Path $descargas 'Informativo Misionero.mp4')).LastWriteTime = (Get-Date).AddMinutes(-5)

$env:VERSEBEAM_IDIOMA = 'es'
# Acá todo corre como administrador, y así WebView2 no mira las variables del
# entorno: solo el registro de la máquina.
$llave = 'HKLM:\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
New-Item -Path $llave -Force | Out-Null
Set-ItemProperty $llave 'versebeam.exe' '--remote-debugging-port=9333 --remote-allow-origins=*'
function Cerrar($p) {
  $null = $p.CloseMainWindow()
  if (-not $p.WaitForExit(10000)) { Foto 'no-cerro'; $p | Stop-Process -Force; throw 'no se cerró al pedírselo' }
}
foreach ($vuelta in 'primera', 'segunda') {
  Write-Host "== Usarlo, $vuelta vez"
  $p = Start-Process $exe -PassThru
  node empaque\usar.cjs 9333 fotos $vuelta
  $como = $LASTEXITCODE
  Foto "pantalla-$vuelta"
  if ($como -ne 0) { $p | Stop-Process -Force; throw "usarlo la $vuelta vez falló" }
  Cerrar $p
}
Remove-Item $llave -Recurse

Write-Host '== Rapidez'
$p = Start-Process $exe -ArgumentList '--medir', 'empaque\prueba.mp4' -PassThru
if (-not $p.WaitForExit(300000)) { Foto 'midiendo'; $p | Stop-Process -Force; throw 'medir no terminó' }
Get-Content medicion.txt -Encoding utf8

Write-Host '== Desinstalar'
$p = Start-Process (Join-Path $instalada 'Update.exe') -ArgumentList '--uninstall', '--silent' -PassThru
$null = $p.WaitForExit(120000)
if (Test-Path $exe) { throw 'el programa sigue después de desinstalar' }
if (-not (Test-Path "$datos\canciones.txt")) { throw 'desinstalar borró las canciones de la iglesia' }
Write-Host 'TODO BIEN'
