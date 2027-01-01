# El instalador de Windows y el paquete portable, en `publicar/`. Corre en Windows
# con vpk y el programa ya compilado (`cargo build --release -p versebeam-app`).
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force paquete | Out-Null
# El mismo nombre y el mismo paquete de siempre: se instala sobre la 0.5.0 y
# encuentra lo guardado.
Copy-Item target/release/versebeam-app.exe paquete/versebeam.exe
Copy-Item LICENSE, LICENCIAS-DE-TERCEROS.md paquete/
vpk pack --packId Versebeam --packTitle Versebeam --packAuthors "Versebeam" `
  --packVersion $version --packDir paquete --mainExe versebeam.exe `
  --framework webview2 `
  --icon crates/versebeam/assets/versebeam.ico `
  --splashImage crates/versebeam/assets/instalador.png --splashProgressColor "#1EC8F0" `
  --outputDir publicar
if ($LASTEXITCODE -ne 0) { throw 'vpk no pudo armar el instalador' }
