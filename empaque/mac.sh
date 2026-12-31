#!/bin/bash
# El instalador de Mac: un solo programa para los dos procesadores, dentro de
# un .dmg, y los archivos con que se actualiza solo. Queda en `publicar/`.
# Corre en una Mac con Rust, .NET, vpk y las páginas ya armadas (`pnpm build`).
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0
# vpk busca .NET en un lugar fijo, y puede no estar ahí: se le dice dónde. Se
# prueba antes de compilar, que tarda.
DOTNET_ROOT=$(dotnet --list-runtimes | sed -n 's/^Microsoft\.NETCore\.App .*\[\(.*\)\/shared\/.*/\1/p' | tail -1)
export DOTNET_ROOT DOTNET_ROLL_FORWARD=Major
vpk --help > /dev/null
for t in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add "$t"
  cargo build --release -p versebeam-app --bin versebeam-app --target "$t"
done

armado=target/mac
rm -rf "$armado" && mkdir -p "$armado" publicar
app=$armado/Versebeam.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/versebeam" \
  target/aarch64-apple-darwin/release/versebeam-app target/x86_64-apple-darwin/release/versebeam-app
sed "s/VERSION/$version/" empaque/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp LICENSE LICENCIAS-DE-TERCEROS.md "$app/Contents/Resources/"
iconos=$armado/versebeam.iconset
mkdir "$iconos"
for n in 16 32 128 256; do
  sips -z $n $n web/img/icono.png --out "$iconos/icon_${n}x$n.png" > /dev/null
  sips -z $((n * 2)) $((n * 2)) web/img/icono.png --out "$iconos/icon_${n}x$n@2x.png" > /dev/null
done
iconutil -c icns "$iconos" -o "$app/Contents/Resources/versebeam.icns"

# Sin cuenta de Apple la firma es «de uno mismo» (-): el sistema avisa la
# primera vez, pero el programa se puede abrir. Sin ninguna, diría que está dañado.
vpk pack --packId Versebeam --packTitle Versebeam --packAuthors Versebeam \
  --packVersion "$version" --packDir "$app" --mainExe versebeam \
  --signAppIdentity "${FIRMA_DE_APPLE:--}" --signEntitlements empaque/versebeam.entitlements \
  --noInst --outputDir publicar

# El .dmg lleva la app como la dejó vpk, con lo que necesita para actualizarse.
portatil=$(ls publicar/*-Portable.zip)
mkdir "$armado/dmg"
ditto -x -k "$portatil" "$armado/dmg"
rm "$portatil"
codesign --verify --deep --strict --verbose=2 "$armado/dmg/Versebeam.app"
ln -s /Applications "$armado/dmg/Applications"
hdiutil create -volname Versebeam -srcfolder "$armado/dmg" -fs HFS+ -format UDZO -ov publicar/Versebeam-mac.dmg
ls -l publicar
