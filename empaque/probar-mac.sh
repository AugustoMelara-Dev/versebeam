#!/bin/bash
# Abre el .dmg como lo haría una iglesia y usa el programa de verdad: que abra,
# que mande a la pantalla y que pase un video. Deja `medicion.txt` y una foto.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
punto=$(mktemp -d)
hdiutil attach -nobrowse -readonly -mountpoint "$punto" publicar/Versebeam-mac.dmg
rm -rf target/instalada && mkdir -p target/instalada
ditto "$punto/Versebeam.app" target/instalada/Versebeam.app
hdiutil detach "$punto"
exe=target/instalada/Versebeam.app/Contents/MacOS/versebeam
lipo -archs "$exe" | grep x86_64 | grep arm64
[ "$("$exe" --version)" = "Versebeam $version" ]
export VERSEBEAM_CONFIG=$(mktemp -d)
# Si algo queda esperando, esta foto dice qué.
(sleep 60 && screencapture -x midiendo.png) > /dev/null 2>&1 &
"$exe" --medir "$@"
cat medicion.txt
"$exe" &
abierto=$!
sleep 12
screencapture -x mac.png || echo "sin permiso para la foto"
kill "$abierto"
