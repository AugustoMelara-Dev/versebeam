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
    $faltan = @('PROMPT.md', 'CLAUDE.md', 'bible.md', 'ESTADO.md', 'decisiones.md',
        'tareas.json', '.claude/settings.json', '.claude/skills/verify/SKILL.md', 'LICENSE') |
        Where-Object { -not (Test-Path $_) }
    if ($faltan) { Write-Host "Faltan: $($faltan -join ', ')"; $global:LASTEXITCODE = 1; return }
    $null = Get-Content tareas.json -Raw | ConvertFrom-Json
    $null = Get-Content .claude/settings.json -Raw | ConvertFrom-Json
}
Invoke-Paso 'Formato' { cargo fmt --all -- --check }
Invoke-Paso 'Clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
Invoke-Paso 'Pruebas y metas 2 a 5 (release)' { cargo test --workspace --release --locked }

Write-Host 'TODO EN VERDE' -ForegroundColor Green
exit 0
