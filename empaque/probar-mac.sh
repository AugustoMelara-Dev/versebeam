#!/bin/bash
# Abre el .dmg como lo haría una iglesia y usa el programa de verdad, con teclas
# y mirando la pantalla: un culto corto, que se recupere si se cae una página, que
# aguante sin el cable del proyector y que se cierre. Deja `medicion.txt` y fotos en `fotos/`.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p fotos
foto() { screencapture -x "fotos/$1.png" || echo "sin permiso para la foto $1"; }
mal() { echo "MAL: $1"; foto mal; exit 1; }

temporal=$(mktemp -d)
abierto=
proyector=
punto=$temporal/dmg
mkdir "$punto"
# Pase lo que pase, no queda nada abierto ni montado.
limpiar() {
  if [ -n "$abierto" ]; then kill -9 "$abierto" 2> /dev/null || true; fi
  if [ -n "$proyector" ]; then kill -9 "$proyector" 2> /dev/null || true; fi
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
# Sin la guía de la primera vez, que pide el nombre de la iglesia.
touch "$VERSEBEAM_CONFIG/preferencias.txt"
export VERSEBEAM_IDIOMA=es
foto antes
# Lo que tarda esta misma Mac con una página vacía: menos que eso no se puede.
swiftc -O -o "$temporal/vacia" empaque/vacia-mac.swift
for _ in 1 2 3 4 5; do "$temporal/vacia"; done
# Si algo queda esperando, esta foto dice qué.
(sleep 60 && screencapture -x fotos/midiendo.png) > /dev/null 2>&1 &
"$exe" --medir "$@"
cat medicion.txt

swiftc -o "$temporal/ventanas" empaque/ventanas.swift
swiftc -o "$temporal/usar" empaque/usar-mac.swift
clang -fobjc-arc -framework AppKit -o "$temporal/segunda-pantalla" empaque/segunda-pantalla.m
usar() { "$temporal/usar" "$abierto" fotos "$1" || mal "no anduvo «$1»"; }
# Una segunda pantalla que hace de proyector. Si el sistema no la da, se usa una.
enchufar() {
  : > "$temporal/pantalla"
  "$temporal/segunda-pantalla" 1280 720 > "$temporal/pantalla" 2>&1 &
  proyector=$!
  sleep 4
  cat "$temporal/pantalla"
  if ! grep -q '^pantalla ' "$temporal/pantalla" || ! kill -0 "$proyector" 2> /dev/null; then proyector=; fi
}

echo "== Abrirlo"
enchufar
"$exe" &
abierto=$!
sleep 15
kill -0 "$abierto" 2> /dev/null || mal "se cerró solo"
foto abierto
"$temporal/ventanas" ver "$abierto" || mal "no se ve ninguna ventana"

echo "== Usarlo con el teclado"
usar culto
"$temporal/ventanas" ver "$abierto"

echo "== Se cae lo que dibuja las páginas"
# En una Mac esos procesos no cuelgan del programa. En esta máquina no hay otro
# que los use.
pkill -9 -f com.apple.WebKit.WebContent || mal "no encontré los procesos que dibujan las páginas"
sleep 5
kill -0 "$abierto" 2> /dev/null || mal "se cerró al caerse una página"
usar volvio

if [ -n "$proyector" ]; then
  echo "== Se saca el cable del proyector y se vuelve a poner"
  kill "$proyector"
  proyector=
  sleep 4
  usar sin-proyector
  enchufar
  [ -n "$proyector" ] || mal "la segunda pantalla no volvió"
  usar con-proyector
else
  echo "OJO: se probó con una sola pantalla"
  usar terminar
fi

echo "== Cerrarlo"
"$temporal/ventanas" cerrar "$abierto" || mal "no se le pudo pedir que se cierre"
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
