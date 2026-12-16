# Lista las DLL que importa un .exe de Windows leyendo su tabla de imports (PE),
# sin herramientas externas. Falla si aparece el runtime de C de Visual Studio:
# el .exe tiene que abrir en una PC sin el «Visual C++ Redistributable».
# Uso: pwsh -NoProfile -File scripts/imports.ps1 [ruta del .exe]
param([string]$Exe = 'target/release/versebeam.exe')
$ErrorActionPreference = 'Stop'
$b = [IO.File]::ReadAllBytes((Resolve-Path $Exe))
function U16([int]$o) { [BitConverter]::ToUInt16($b, $o) }
function U32([int]$o) { [BitConverter]::ToUInt32($b, $o) }

$pe = U32 0x3C
if ((U32 $pe) -ne 0x4550) { throw "$Exe no es un ejecutable PE." }
$opt = $pe + 24
$dirs = if ((U16 $opt) -eq 0x20B) { $opt + 112 } else { $opt + 96 }   # PE32+ o PE32
$importRva = U32 ($dirs + 8)
$secciones = $opt + (U16 ($pe + 20))
$n = U16 ($pe + 6)
function Offset([uint32]$rva) {
    for ($i = 0; $i -lt $n; $i++) {
        $s = $secciones + 40 * $i
        $va = U32 ($s + 12); $tam = [Math]::Max((U32 ($s + 8)), (U32 ($s + 16)))
        if ($rva -ge $va -and $rva -lt $va + $tam) { return $rva - $va + (U32 ($s + 20)) }
    }
    throw "RVA $rva fuera de las secciones."
}
$dlls = @()
for ($d = Offset $importRva; (U32 ($d + 12)) -ne 0; $d += 20) {
    $o = Offset (U32 ($d + 12)); $fin = $o
    while ($b[$fin] -ne 0) { $fin++ }
    $dlls += [Text.Encoding]::ASCII.GetString($b, $o, $fin - $o)
}
$dlls | ForEach-Object { Write-Output "   $_" }
$malas = $dlls | Where-Object { $_ -match '^(VCRUNTIME|MSVCP|api-ms-win-crt-)' }
if ($malas) {
    Write-Output "FALLA: el .exe necesita el runtime de C de Visual Studio: $($malas -join ', ')"
    exit 1
}
Write-Output "imports: $($dlls.Count) DLL del sistema, sin VCRUNTIME140.dll"
exit 0
