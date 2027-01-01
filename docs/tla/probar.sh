#!/bin/bash
# Corre los modelos de esta carpeta. Los buenos tienen que cumplir todo; los
# `_mal_` llevan una falla puesta a propósito y tienen que caer en la propiedad
# que nombra su primera línea: si no, el modelo no la está mirando.
#   docs/tla/probar.sh tla2tools.jar [cuántos a la vez] [los que empiezan con…]
set -euo pipefail
jar=$(realpath "$1") a_la_vez=${2:-2} cuales=${3:-}
cd "$(dirname "$0")"
salida=$(mktemp -d)
trap 'rm -rf "$salida"' EXIT

uno() {
  n=${1%.cfg} modelo=${1%%_mal_*} log=$salida/$n.log termina=()
  modelo=${modelo%.cfg}
  grep -qs '^\\\* termina' "$modelo.cfg" && termina=(-deadlock)
  codigo=0
  # Cada uno con su carpeta: TLC desempaqueta ahí, y dos a la vez se pisaban.
  mkdir "$salida/$n.tmp"
  java -Djava.io.tmpdir="$salida/$n.tmp" -XX:+UseParallelGC -Xmx3g -cp "$jar" tlc2.TLC -workers 2 "${termina[@]}" \
    -metadir "$salida/$n" -config "$1" "$modelo.tla" > "$log" 2>&1 || codigo=$?
  rm -rf "${salida:?}/$n" "${salida:?}/$n.tmp"
  estados=$(sed -n 's/.* \([0-9,]*\) distinct states found.*/\1/p' "$log" | tail -1)
  falla=$(sed -n 's/^\\\* falla: \([A-Za-z]*\).*/\1/p' "$1")
  if [ -z "$falla" ]; then
    if [ "$codigo" -eq 0 ] && grep -q 'No error has been found' "$log"; then echo "ok   $n: cumple todo, $estados estados"; return; fi
  elif grep -qE "(Invariant|Action property|property) $falla (is|was) violated" "$log"; then
    echo "ok   $n: cae en $falla"; return
  elif grep -q 'Temporal properties were violated' "$log" && [ "$(sed -n '/^PROPERT/,/^[A-Z]* *$/p' "$1" | grep -c "$falla")" -gt 0 ]; then
    echo "ok   $n: cae en $falla"; return
  fi
  echo "MAL  $n (esperaba ${falla:-que cumpla todo})"
  grep -v '^Progress' "$log" | tail -25
  return 1
}
export -f uno
export jar salida
# xargs termina con error si alguno falló.
printf '%s\n' "$cuales"*.cfg | xargs -P "$a_la_vez" -I{} bash -c 'set -u; uno {}'
echo "TODO EN VERDE"
