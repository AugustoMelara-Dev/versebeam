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

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Foto($nombre) {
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
  # La X del panel. La «ventana principal» de un proceso puede ser la del
  # proyector, que no se cierra sola.
  $t0 = Get-Date
  $pedido = [Ventanas]::Cerrar($p.Id, 'Versebeam')
  if (-not $p.WaitForExit(10000)) {
    Foto 'no-cerro'
    $p.Refresh()
    $veo = "pedido: $pedido, responde: $($p.Responding), hilos: $($p.Threads.Count), ventanas: $([Ventanas]::Todas($p.Id))"
    # Qué estaba haciendo cada hilo.
    $cdb = 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe'
    if (Test-Path $cdb) { & $cdb -p $p.Id -y "$PWD\target\release;srv*C:\simbolos*https://msdl.microsoft.com/download/symbols" -c '~*kn 40; qd' 2>&1 | Select-Object -Last 500 | Out-Host }
    else { Write-Host 'no hay cdb para mirar los hilos' }
    $p | Stop-Process -Force
    if (Test-Path dijo.txt) { Write-Host "dijo: $(Get-Content dijo.txt -Raw)" }
    throw "no se cerró al pedírselo ($veo)"
  }
  # Más de 3 segundos: se había trabado, y el programa se cortó solo.
  Write-Host "     cerrarlo: $([int]((Get-Date) - $t0).TotalMilliseconds) ms"
}

# Las ventanas como las ve Windows, en píxeles de verdad.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Ventanas {
  [StructLayout(LayoutKind.Sequential)] public struct Marco { public int X, Y, Derecha, Abajo; }
  [StructLayout(LayoutKind.Sequential)] public struct Monitor { public int Largo; public Marco Todo, Libre; public uint Banderas; }
  delegate bool Cada(IntPtr v, IntPtr x);
  [DllImport("user32.dll")] static extern bool EnumWindows(Cada c, IntPtr x);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr v, out uint proceso);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr v, StringBuilder t, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr v);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr v, out Marco m);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr v, uint como);
  [DllImport("user32.dll")] static extern bool GetMonitorInfoW(IntPtr m, ref Monitor i);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr v, IntPtr detras, int x, int y, int ancho, int alto, uint como);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr v, uint que, IntPtr a, IntPtr b);
  [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);

  static IntPtr Buscar(int proceso, string titulo) {
    SetThreadDpiAwarenessContext(new IntPtr(-4));
    IntPtr hallada = IntPtr.Zero;
    EnumWindows((v, x) => {
      uint p; GetWindowThreadProcessId(v, out p);
      var t = new StringBuilder(200); GetWindowTextW(v, t, 200);
      if (p != proceso || t.ToString() != titulo) return true;
      hallada = v;
      return false;
    }, IntPtr.Zero);
    return hallada;
  }
  static string Dicho(Marco m) { return m.X + "," + m.Y + " " + (m.Derecha - m.X) + "x" + (m.Abajo - m.Y); }
  /// "" si la ventana se ve y cubre su monitor entero; si no, qué pasa.
  public static string QueFalta(int proceso, string titulo) {
    IntPtr v = Buscar(proceso, titulo);
    if (v == IntPtr.Zero) return "no está la ventana";
    if (!IsWindowVisible(v)) return "no se ve";
    Marco m; GetWindowRect(v, out m);
    var i = new Monitor(); i.Largo = Marshal.SizeOf(typeof(Monitor));
    if (!GetMonitorInfoW(MonitorFromWindow(v, 2), ref i)) return "no se pudo leer el monitor";
    string esta = Dicho(m), va = Dicho(i.Todo);
    return esta == va ? "" : "mide " + esta + " y el monitor " + va;
  }
  /// Lo que hace la X.
  public static bool Cerrar(int proceso, string titulo) {
    IntPtr v = Buscar(proceso, titulo);
    return v != IntPtr.Zero && PostMessageW(v, 0x0010, IntPtr.Zero, IntPtr.Zero);
  }
  public static string Todas(int proceso) {
    var todas = new StringBuilder();
    EnumWindows((v, x) => {
      uint p; GetWindowThreadProcessId(v, out p);
      var t = new StringBuilder(200); GetWindowTextW(v, t, 200);
      if (p == proceso && IsWindowVisible(v)) todas.Append("[" + t + "] ");
      return true;
    }, IntPtr.Zero);
    return todas.ToString();
  }
  /// La achica sin avisarle, como Windows al pasarla a una pantalla con otra escala.
  public static bool Achicar(int proceso, string titulo) {
    return SetWindowPos(Buscar(proceso, titulo), IntPtr.Zero, 0, 0, 640, 480, 0x0014);
  }
}
'@
$proyeccion = 'Versebeam: proyección'
function Cubre($p, $cuando) {
  $fin = (Get-Date).AddSeconds(5)
  do { $falta = [Ventanas]::QueFalta($p.Id, $proyeccion); if (-not $falta) { Write-Host "bien · cubre la pantalla $cuando"; return }; Start-Sleep -Milliseconds 100 } while ((Get-Date) -lt $fin)
  Foto 'no-cubre'
  throw "la proyección no cubre la pantalla ${cuando}: $falta"
}
function Usar($que) {
  # A la consola: si no, sería parte de lo que devuelve quien la llama.
  node empaque\usar.cjs 9333 fotos $que | Out-Host
  if ($LASTEXITCODE -ne 0) { Foto "mal-$que"; throw "«$que» falló" }
}
# El navegador de esta app, sin los de otros programas: cuelga de su proceso, y
# de él los que dibujan cada página.
function Navegador($p) {
  Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe' AND ParentProcessId=$($p.Id)" | Where-Object CommandLine -NotMatch '--type='
}
function Dibujantes($p) {
  foreach ($n in Navegador $p) {
    Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe' AND ParentProcessId=$($n.ProcessId)" | Where-Object CommandLine -Match '--type=renderer'
  }
}
# Mata lo que dibuja las páginas, como cuando falta memoria. Devuelve el
# programa que queda abierto: el mismo, o el que se abrió en su lugar.
function Caidas($p) {
  Usar 'mandar'
  Cubre $p 'al mandar'
  if (-not [Ventanas]::Achicar($p.Id, $proyeccion)) { throw 'no se pudo achicar la proyección' }
  Cubre $p 'aunque algo la achique'

  Write-Host '== Se caen las dos páginas'
  $d = @(Dibujantes $p)
  if (-not $d) { Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Format-List ProcessId, ParentProcessId, CommandLine | Out-Host; throw 'no encontré los procesos que dibujan las páginas' }
  # Todos en una orden: de a uno, la página que vuelve podría usar uno que
  # falta matar, y serían dos caídas.
  Stop-Process -Id $d.ProcessId -Force -ErrorAction SilentlyContinue
  Start-Sleep 4
  Cubre $p 'después de caerse'
  Usar 'volvio'

  Write-Host '== Se cae el navegador entero'
  # En el primer minuto no se abre de nuevo: sería para caerse otra vez.
  $falta = 65 - ((Get-Date) - $p.StartTime).TotalSeconds
  if ($falta -gt 0) { Start-Sleep -Milliseconds ([int]($falta * 1000)) }
  Stop-Process -Id @(Navegador $p).ProcessId -Force
  if (-not $p.WaitForExit(20000)) { Foto 'no-se-reabrio'; throw 'con el navegador caído, el programa quedó abierto sin ventanas' }
  for ($i = 0; $i -lt 100 -and -not ($otro = Get-Process versebeam -ErrorAction SilentlyContinue | Select-Object -First 1); $i++) { Start-Sleep -Milliseconds 100 }
  if (-not $otro) { throw 'no se abrió de nuevo' }
  Usar 'reabrio'
  $otro
}
# ¿Está blanco el medio de la pantalla? El panel y la proyección son oscuros.
function Blanco {
  $b = New-Object System.Drawing.Bitmap 1, 1
  $g = [System.Drawing.Graphics]::FromImage($b)
  $r = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  try {
    foreach ($x in 0.2, 0.5, 0.8) {
      foreach ($y in 0.3, 0.5, 0.7) {
        $g.CopyFromScreen([int]($r.Width * $x), [int]($r.Height * $y), 0, 0, $b.Size)
        $c = $b.GetPixel(0, 0)
        if ($c.R + $c.G + $c.B -lt 720) { return $false }
      }
    }
    return $true
  } catch { return $false } finally { $g.Dispose(); $b.Dispose() }
}

foreach ($vuelta in 'primera', 'segunda') {
  Write-Host "== Usarlo, $vuelta vez"
  $ya_era_blanco = Blanco
  $p = Start-Process $exe -PassThru
  $blancas = 0
  $fin = (Get-Date).AddSeconds(5)
  while ((Get-Date) -lt $fin) {
    if (Blanco) { $blancas++; if ($blancas -eq 1) { Foto "blanco-$vuelta" } }
    Start-Sleep -Milliseconds 30
  }
  if ($ya_era_blanco) { Write-Host 'el escritorio ya era blanco: no se sabe si abre en blanco' }
  elseif ($blancas -gt 2) { $p | Stop-Process -Force; throw "al abrir se vio una ventana blanca ($blancas veces)" }
  node empaque\usar.cjs 9333 fotos $vuelta
  $como = $LASTEXITCODE
  Foto "pantalla-$vuelta"
  if ($como -ne 0) { $p | Stop-Process -Force; throw "usarlo la $vuelta vez falló" }
  if ($vuelta -eq 'segunda') { $p = Caidas $p }
  Cerrar $p
}
# Espera a que se vea el panel. Devuelve el programa que lo muestra: si no pudo
# abrir las ventanas, es la copia que se abrió en su lugar.
function Aparece($p) {
  $t0 = Get-Date
  do {
    foreach ($x in @(Get-Process versebeam -ErrorAction SilentlyContinue)) {
      if ([Ventanas]::Todas($x.Id) -match '\[Versebeam\]') {
        Write-Host "     abrirlo: $([int]((Get-Date) - $t0).TotalMilliseconds) ms$(if ($x.Id -ne $p.Id) { ', con otra copia' })"
        return $x
      }
    }
    Start-Sleep -Milliseconds 50
  } while (((Get-Date) - $t0).TotalSeconds -lt 60)
  Foto 'no-aparecio'
  Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Format-List ProcessId, ParentProcessId, CommandLine | Out-Host
  throw 'se abrió y no apareció ninguna ventana'
}
Write-Host '== Abrirlo y cerrarlo, diez veces'
foreach ($i in 1..10) {
  $p = Aparece (Start-Process $exe -PassThru -RedirectStandardError dijo.txt)
  # Apenas se ve, y también más tarde.
  Start-Sleep -Milliseconds (250 * $i)
  Cerrar $p
}
Write-Host 'bien · abre y cierra siempre'
# Con otras opciones para el navegador y el de antes todavía cerrándose, como
# apenas se instala una versión nueva.
Write-Host '== Abrirlo apenas cambió el navegador'
Remove-Item $llave -Recurse
Cerrar (Aparece (Start-Process $exe -PassThru))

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
