# Verificacion completa de Versebeam. Termina en 0 solo si todo esta en verde.
# Uso: pwsh -NoProfile -File scripts/check.ps1
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

function Invoke-Paso([string]$nombre, [scriptblock]$accion) {
    Write-Host "== $nombre" -ForegroundColor Cyan
    $reloj = [Diagnostics.Stopwatch]::StartNew()
    $global:LASTEXITCODE = 0
    & $accion
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FALLO: $nombre (codigo $LASTEXITCODE)" -ForegroundColor Red
        exit 1
    }
    Write-Host ("   ok en {0:N1} s" -f $reloj.Elapsed.TotalSeconds) -ForegroundColor Green
}

Invoke-Paso 'Archivos del proyecto' {
    # Lo que un clon limpio necesita. Las notas de trabajo (PROMPT.md, CLAUDE.md,
    # bible.md, ESTADO.md, tareas.json, informe.md, .claude/) quedan solo en el
    # disco del dueño: si alguna vuelve a entrar al repo, falla.
    $faltan = @('README.md', 'LICENSE', 'LICENCIAS-DE-TERCEROS.md', 'decisiones.md', 'PRUEBA_EN_IGLESIA.md',
        '.cargo/config.toml', 'Cargo.lock', 'guiones/culto.txt') |
        Where-Object { -not (Test-Path $_) }
    if ($faltan) { Write-Host "Faltan: $($faltan -join ', ')"; $global:LASTEXITCODE = 1; return }
    $privados = @(git ls-files -- PROMPT.md CLAUDE.md bible.md ESTADO.md tareas.json informe.md .claude)
    if ($privados) { Write-Host "Están en el repo y no deben: $($privados -join ', ')"; $global:LASTEXITCODE = 1; return }
    if (Test-Path tareas.json) { $null = Get-Content tareas.json -Raw | ConvertFrom-Json }
}
Invoke-Paso 'Formato' { cargo fmt --all -- --check }
Invoke-Paso 'Clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
Invoke-Paso 'Pruebas, metas 2 a 5 y capturas de referencia (release)' { cargo test --workspace --release --locked }
Invoke-Paso 'Ejecutable (release)' { cargo build --release --locked -p versebeam }
$exe = 'target/release/versebeam.exe'
Invoke-Paso 'Guion de culto' {
    Remove-Item salida/guion -Recurse -Force -ErrorAction SilentlyContinue
    & $exe --guion guiones/culto.txt --salida salida/guion | Out-Host
    if ($LASTEXITCODE -ne 0) { return }
    $n = (Get-ChildItem salida/guion -Filter *.png).Count
    if ($n -ne 22) { Write-Host "Se esperaban 22 capturas y hay $n"; $global:LASTEXITCODE = 1 }
}
Invoke-Paso 'Modo captura' {
    Remove-Item salida/captura -Recurse -Force -ErrorAction SilentlyContinue
    foreach ($t in '1920x1080', '1366x768', '1024x768') {
        foreach ($tema in 'oscuro', 'claro') {
            & $exe --captura 'jn 3:16' --tema $tema --tam $t --salida "salida/captura/jn316-$t-$tema.png" | Out-Host
            if ($LASTEXITCODE -ne 0) { return }
        }
    }
    & $exe --captura 'jn316' --vista panel --tam 1366x768 --salida salida/captura/panel.png | Out-Host
    if ($LASTEXITCODE -ne 0) { return }
    & $exe --captura 'jn 3:17' --antes 'jn 3:16' --momento 120 --salida salida/captura/transicion.png | Out-Host
    if ($LASTEXITCODE -ne 0) { return }
    & $exe --captura 'xyz' --salida salida/captura/mal.png 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) { Write-Host 'Una cita inválida tendría que fallar'; $global:LASTEXITCODE = 1; return }
    $global:LASTEXITCODE = 0
    $n = (Get-ChildItem salida/captura -Filter *.png).Count
    if ($n -ne 8) { Write-Host "Se esperaban 8 capturas y hay $n"; $global:LASTEXITCODE = 1 }
}
Invoke-Paso 'Imports del ejecutable (sin VCRUNTIME140.dll)' { pwsh -NoProfile -File scripts/imports.ps1 $exe }
Invoke-Paso 'Tamaño del ejecutable (meta 6: menos de 45 MB con las láminas)' {
    $mb = (Get-Item $exe).Length / 1MB
    Write-Host ("   {0:N1} MB" -f $mb)
    if ($mb -ge 45) { $global:LASTEXITCODE = 1 }
}

Write-Host 'TODO EN VERDE' -ForegroundColor Green
exit 0
