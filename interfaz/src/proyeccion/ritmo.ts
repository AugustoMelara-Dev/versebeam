// `versebeam --medir`: cuántos cuadros por segundo dibuja la proyección, y
// cuántos pierde el video. Se carga solo cuando se mide.
import { medir } from "@/nucleo";

const CADA = 500;
let cuadros = 0;
let desde = performance.now();
let antes = { v: null as HTMLVideoElement | null, hechos: 0, perdidos: 0 };

/** De cada 100 cuadros del video, los que no llegaron a verse; -1 sin video. */
function perdidos() {
  const v = [...document.querySelectorAll("video")].find((x) => !x.paused) ?? null;
  const q = v?.getVideoPlaybackQuality?.();
  const [a, ahora] = [antes, { v, hechos: q?.totalVideoFrames ?? 0, perdidos: q?.droppedVideoFrames ?? 0 }];
  antes = ahora;
  const hechos = ahora.hechos - a.hechos;
  return v && v === a.v && hechos > 0 ? (100 * (ahora.perdidos - a.perdidos)) / hechos : -1;
}

function contar(t: number) {
  cuadros++;
  if (t - desde >= CADA) {
    medir({ tipo: "ritmo", porSegundo: (1000 * cuadros) / (t - desde), perdidos: perdidos() });
    cuadros = 0;
    desde = t;
  }
  requestAnimationFrame(contar);
}
requestAnimationFrame((t) => {
  desde = t;
  requestAnimationFrame(contar);
});
