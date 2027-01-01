#!/bin/bash
# Abre el .dmg como lo haría una iglesia y usa el programa de verdad: que abra,
# que mande a la pantalla, que pase un video, que se recupere si se cae una
# página y que se cierre. Deja `medicion.txt` y fotos en `fotos/`.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p fotos
foto() { screencapture -x "fotos/$1.png" || echo "sin permiso para la foto $1"; }
mal() { echo "MAL: $1"; foto mal; exit 1; }

temporal=$(mktemp -d)
abierto=
punto=$temporal/dmg
mkdir "$punto"
# Pase lo que pase, no queda nada abierto ni montado.
limpiar() {
  if [ -n "$abierto" ]; then kill -9 "$abierto" 2> /dev/null || true; fi
  hdiutil detach -force "$punto" > /dev/null 2>&1 || true
  rm -rf "$temporal"
}
trap limpiar EXIT

hdiutil attach -nobrowse -readonly -mountpoint "$punto" publicar/Versebeam-mac.dmg
ditto "$punto/Versebeam.app" "$temporal/Versebeam.app"
hdiutil detach "$punto"
exe=$temporal/Versebeam.app/Contents/MacOS/versebeam
archs=$(lipo -archs "$exe")
[[ $archs == *x86_64* && $archs == *arm64* ]] || mal "es solo para $archs"
dicho=$("$exe" --version)
[ "$dicho" = "Versebeam $version" ] || mal "--version dice «$dicho»"

export VERSEBEAM_CONFIG=$temporal/config
mkdir "$VERSEBEAM_CONFIG"
# Si algo queda esperando, esta foto dice qué.
(sleep 60 && screencapture -x fotos/midiendo.png) > /dev/null 2>&1 &
"$exe" --medir "$@"
cat medicion.txt

echo "== Abrirlo"
"$exe" &
abierto=$!
sleep 15
kill -0 "$abierto" 2> /dev/null || mal "se cerró solo"
foto abierto
swift empaque/ventanas.swift ver "$abierto" || mal "no se ve ninguna ventana"

echo "== Se cae lo que dibuja las páginas"
# En una Mac esos procesos no cuelgan del programa. En esta máquina no hay otro
# que los use.
if pkill -9 -f com.apple.WebKit.WebContent; then
  sleep 5
  kill -0 "$abierto" 2> /dev/null || mal "se cerró al caerse una página"
  pgrep -f com.apple.WebKit.WebContent > /dev/null || mal "las páginas no volvieron"
  # Que el panel esté dibujado y lo diga se mira en la foto.
  foto volvio
else
  mal "no encontré los procesos que dibujan las páginas"
fi

echo "== Cerrarlo"
swift empaque/ventanas.swift cerrar "$abierto" || mal "no se le pudo pedir que se cierre"
for _ in $(seq 20); do
  kill -0 "$abierto" 2> /dev/null || break
  sleep 0.5
done
if kill -0 "$abierto" 2> /dev/null; then mal "no se cerró al pedírselo"; fi
codigo=0
wait "$abierto" || codigo=$?
abierto=
[ "$codigo" -eq 0 ] || mal "terminó con $codigo"
echo "TODO BIEN"
