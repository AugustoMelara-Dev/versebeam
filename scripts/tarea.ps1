# Verifica una tarea de tareas.json que no tiene una prueba de cargo propia.
# Uso: pwsh -NoProfile -File scripts/tarea.ps1 <id>
# No abre ventanas ni toca el teclado.
param([Parameter(Mandatory)][string]$Id)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

# La frase y el nombre van codificados: este archivo tampoco puede traerlos escritos.
$utf8 = [Text.Encoding]::UTF8
$FRASE = $utf8.GetString([Convert]::FromBase64String('UHJveWVjdG8gaW5kZXBlbmRpZW50ZSwgc2luIHJlbGFjacOzbiBvZmljaWFsIGNvbiBsYSBJZ2xlc2lhIEFkdmVudGlzdGEgZGVsIFPDqXB0aW1vIETDrWE='))
$NOMBRE = $utf8.GetString([Convert]::FromBase64String('KD9pKWFkdmVudA=='))

function Fallar([string]$m) { Write-Output "FALLA ($Id): $m"; exit 1 }
function Exigir([string]$ruta) { if (-not (Test-Path $ruta)) { Fallar "falta $ruta" } }
function Texto([string]$ruta) { Exigir $ruta; Get-Content $ruta -Raw -Encoding utf8 }
function Archivos-Del-Repo { git ls-files -co --exclude-standard | Where-Object { $_ -notmatch '^(target|salida)/' } }

switch ($Id) {
    'o0-archivos' {
        foreach ($f in 'PROMPT.md', 'CLAUDE.md', 'ESTADO.md', 'tareas.json', 'decisiones.md', 'bible.md', '.claude/settings.json', '.claude/skills/verify/SKILL.md', 'LICENSE') { Exigir $f }
        $null = Get-Content tareas.json -Raw | ConvertFrom-Json
        Write-Output 'o0-archivos: están los archivos del proyecto y tareas.json se lee'
    }
    'o3-captura' {
        $exe = 'target/release/versebeam.exe'; Exigir $exe
        $dir = 'salida/tarea-captura'; Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
        & $exe --captura 'jn316' --tam 1024x768 --salida "$dir/jn316.png" | Out-Null
        & $exe --captura 'jn316' --vista panel --salida "$dir/panel.png" | Out-Null
        foreach ($f in 'jn316.png', 'panel.png') { Exigir "$dir/$f" }
        & $exe --captura 'xyz' --salida "$dir/mal.png" 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { Fallar 'una cita inválida no falló' }
        Write-Output 'o3-captura: proyección y panel dibujados sin pantalla; una cita inválida falla'
    }
    'o3-guion' {
        $exe = 'target/release/versebeam.exe'; Exigir $exe
        $dir = 'salida/tarea-guion'; Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
        # Con «| Out-String» PowerShell espera al programa (es de ventanas) y no le cierra la salida.
        $out = & $exe --guion guiones/culto.txt --salida $dir | Out-String
        if ($LASTEXITCODE -ne 0) { Fallar 'el guion falló' }
        $n = (Get-ChildItem $dir -Filter *.png).Count
        if ($n -ne 22) { Fallar "se esperaban 22 capturas y hay $n" }
        ($out -split "`n") | Select-String 'Teclas|diapositiva'
    }
    'i-septima' {
        cargo test --release --locked -p versebeam-core --test meta3_caben 2>&1 | Select-String 'test result'
        if ($LASTEXITCODE -ne 0) { Fallar 'la meta 3 falla' }
        $r = Texto 'target/metas/meta3.txt'
        if ($r -notmatch ', 0 fallas') { Fallar $r }
        Write-Output "i-septima: ninguna línea, cita ni nombre de Biblia toca la séptima columna. $r"
    }
    'i-comparar' {
        $d = Texto 'diseno/diferencias.md'
        if ($d -match '(?i)—\s*pendiente|\*\*pendiente\*\*|\|\s*pendiente') { Fallar 'hay una diferencia pendiente' }
        if ($d -notmatch 'Ninguna queda pendiente') { Fallar 'diferencias.md no cierra la lista' }
        foreach ($r in Get-ChildItem refs -Filter *.png) {
            $clave = ($r.BaseName -split '-')[0]
            if ($d -notmatch [regex]::Escape($clave)) { Fallar "la referencia $($r.Name) no está comparada" }
        }
        $app = (Get-ChildItem crates/versebeam/tests/capturas -Filter *.png).Count
        if ($app -lt 30) { Fallar "hay $app capturas de la app; se esperaban todas las vistas" }
        Write-Output "i-comparar: $((Get-ChildItem refs -Filter *.png).Count) referencias, $app capturas de la app, ninguna diferencia pendiente"
    }
    'o5-romper' {
        $t = Texto 'revision/ola5.md'
        if ($t -notmatch 'Hallazgos graves abiertos: 0') { Fallar 'la ola 5 tiene hallazgos graves abiertos' }
        Write-Output 'o5-romper: ola 5 cerrada sin hallazgos graves abiertos'
    }
    'o6-exe' {
        $exe = 'target/release/versebeam.exe'
        Exigir $exe
        $mb = (Get-Item $exe).Length / 1MB
        if ($mb -ge 45) { Fallar ("pesa {0:N1} MB" -f $mb) }
        # El ícono de 256 px tiene que estar adentro del .exe, byte por byte.
        $ico = [IO.File]::ReadAllBytes('crates/versebeam/assets/versebeam.ico')
        $n = $ico[4]; $e = 6 + 16 * ($n - 1)
        $largo = [BitConverter]::ToInt32($ico, $e + 8); $desde = [BitConverter]::ToInt32($ico, $e + 12)
        $png = [Text.Encoding]::Latin1.GetString($ico, $desde, $largo)
        $bin = [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes($exe))
        if ($bin.IndexOf($png, [StringComparison]::Ordinal) -lt 0) { Fallar 'el .exe no trae el ícono' }
        Write-Output ("o6-exe: {0:N1} MB, con el ícono de siete arcos" -f $mb)
    }
    'o6-readme' {
        $r = Texto 'README.md'
        $frase = $FRASE
        if (-not $r.Contains($frase)) { Fallar 'falta la frase de independencia exacta' }
        $gif = [regex]::Match($r, '\(([^)]+\.gif)\)').Groups[1].Value
        if (-not $gif) { Fallar 'el README no muestra un GIF' }
        Exigir $gif
        if ($r -notmatch 'Formato' -or $r -notmatch 'USFX') { Fallar 'falta el formato de importación' }
        Exigir 'LICENSE'
        $l = Texto 'LICENCIAS-DE-TERCEROS.md'
        foreach ($x in 'Inter', 'Noto Serif', 'Reina-Valera 1909', 'SIL Open Font License') { if (-not $l.Contains($x)) { Fallar "las licencias no nombran $x" } }
        Exigir 'crates/versebeam-core/fuentes/OFL-Inter.txt'
        Exigir 'crates/versebeam-core/fuentes/OFL-NotoSerif.txt'
        Write-Output "o6-readme: README con GIF ($gif), frase, formato y licencias"
    }
    'o6-marcas' {
        $malos = @()
        foreach ($f in Archivos-Del-Repo) {
            if ($f -match '\.(png|ico|ttf|gif|lock)$') { continue }
            $lineas = Select-String -Path $f -Pattern $NOMBRE -Encoding utf8 -ErrorAction SilentlyContinue
            foreach ($l in $lineas) {
                if ($f -eq 'README.md' -and $l.Line.Contains($FRASE)) { continue }
                $malos += "${f}:$($l.LineNumber)"
            }
        }
        if ($malos) { Fallar "aparece el nombre o la letra en: $($malos -join ', ')" }
        $menciones = (Select-String -Path README.md -Pattern $NOMBRE -Encoding utf8).Count
        if ($menciones -ne 1) { Fallar "el README menciona el nombre $menciones veces; tiene que ser 1" }
        if (Archivos-Del-Repo | Where-Object { $_ -match "$NOMBRE|(?i)logo" -and $_ -notmatch '\.rs$' }) { Fallar 'hay un archivo de logo o con el nombre' }
        Write-Output 'o6-marcas: ningún archivo trae el logo, el nombre ni la letra; una sola mención, en el README'
    }
    'o6-ci' {
        $ci = Texto '.github/workflows/ci.yml'
        foreach ($x in 'windows-latest', 'macos-latest', 'cargo test', 'cargo clippy', '--locked') { if (-not $ci.Contains($x)) { Fallar "el CI no tiene $x" } }
        Write-Output 'o6-ci: CI para Windows y macOS escrito (correrlo necesita GitHub: [NO VERIFICADO] hasta el push)'
    }
    'o6-clon' {
        $tmp = Join-Path ([IO.Path]::GetTempPath()) ("versebeam-clon-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
        git clone --quiet . $tmp
        if ($LASTEXITCODE -ne 0) { Fallar 'no se pudo clonar' }
        Push-Location $tmp
        try {
            $env:CARGO_TARGET_DIR = Join-Path $tmp 'target'
            cargo build --release --locked -p versebeam 2>&1 | Select-Object -Last 2
            if ($LASTEXITCODE -ne 0) { Fallar 'el clon limpio no compila' }
            cargo test --release --locked -p versebeam-core --lib 2>&1 | Select-String 'test result'
            if ($LASTEXITCODE -ne 0) { Fallar 'las pruebas del clon fallan' }
            & "$tmp/target/release/versebeam.exe" --captura 'jn316' --salida "$tmp/jn316.png" | Out-Null
            if (-not (Test-Path "$tmp/jn316.png")) { Fallar 'el .exe del clon no dibuja' }
        } finally {
            Pop-Location
            Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
            Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
        }
        Write-Output 'o6-clon: un clon limpio compila con los pasos del README, pasa sus pruebas y dibuja'
    }
    'o6-informe' {
        $i = Texto 'informe.md'
        foreach ($x in 'p50', 'máximo', 'Meta 1', 'Meta 7', 'arranques', 'Enter hasta') { if (-not $i.Contains($x)) { Fallar "el informe no tiene «$x»" } }
        if ($i -match '\[NO VERIFICADO\]' -and $i -notmatch 'dos pantallas') { Fallar 'hay afirmaciones sin verificar fuera de la prueba en la iglesia' }
        $p = Texto 'PRUEBA_EN_IGLESIA.md'
        if ($p -notmatch 'F5' -or $p -notmatch 'F6') { Fallar 'PRUEBA_EN_IGLESIA.md no recorre las teclas' }
        Write-Output 'o6-informe: informe.md y PRUEBA_EN_IGLESIA.md listos'
    }
    default { Fallar 'no conozco esa tarea' }
}
exit 0
