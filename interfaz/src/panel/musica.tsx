// La música suena acá, en el panel, y no en la proyección: no puede tocar lo
// que ve la iglesia.
import { ListMusic, Pause, Play, Square, Volume2 } from "lucide-react";
import { cn } from "cn";
import { useEffect, useLayoutEffect, useRef } from "react";
import { Button } from "@/components/ui/button";
import { Slider } from "@/components/ui/slider";
import { reloj } from "@/cuadro";
import { haz, medir, type Tiempos, urlDe, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { alBuscador, BotonDibujo } from "./piezas";

function Sonido({ m, volumen }: { m: NonNullable<Tiempos["musica"]>; volumen: number }) {
  const audio = useRef<HTMLAudioElement>(null);
  const { envio, corre, saltos, desde } = m;
  useLayoutEffect(() => { audio.current!.volume = volumen / 100; }, [volumen]);
  useLayoutEffect(() => {
    if (Math.abs(audio.current!.currentTime - desde) > 0.05) audio.current!.currentTime = desde;
  }, [saltos]);
  useLayoutEffect(() => {
    const a = audio.current!;
    if (!corre) return a.pause();
    a.play().catch((x: DOMException) => { if (x.name !== "AbortError") medir({ tipo: "fallo", envio }); });
  }, [corre]);
  useEffect(() => {
    const a = audio.current!;
    return () => { a.pause(); a.removeAttribute("src"); a.load(); };
  }, []);
  const avance = () => {
    const a = audio.current!;
    if (Number.isFinite(a.duration)) medir({ tipo: "avance", envio, segundos: a.currentTime, total: a.duration });
  };
  return (
    <audio ref={audio} src={urlDe(m.id)} preload="auto" onTimeUpdate={avance} onLoadedMetadata={avance} onSeeked={avance}
      onEnded={() => medir({ tipo: "termino", envio })} onError={() => medir({ tipo: "fallo", envio })} />
  );
}

export function Musica() {
  const { musica: m } = usar("tiempos");
  const volumen = usarDe("estado", (e) => e.volumenMusica);
  if (!m) return null;
  return (
    <div className="flex min-w-0 items-center gap-1 text-sm whitespace-nowrap text-tenue" role="group" aria-label={t("musica")}>
      <Sonido key={m.envio} m={m} volumen={volumen} />
      <BotonDibujo icono={m.corre ? Pause : Play} nombre={t(m.corre ? "musica.pausar" : "musica.seguir")} tecla={t("tecla.pausa")} lado="top" className="text-blanco" onClick={() => haz({ tipo: "pausaMusica" })} />
      <Button variant="outline" size="sm" className="h-7" onClick={() => haz({ tipo: "pararMusica" })}><Square strokeWidth={1.75} />{t("musica.parar_corto")}</Button>
      {m.puedeSeguir && (
        <BotonDibujo icono={ListMusic} nombre={t(m.sigue ? "musica.letra_sola" : "musica.letra_a_mano")} lado="top" aria-pressed={m.sigue}
          className={cn(m.sigue && "bg-caja3 text-celeste hover:text-celeste")} onClick={() => haz({ tipo: "seguirMusica", si: !m.sigue })} />
      )}
      <span className="max-w-40 truncate text-tinta @max-[420px]:hidden">{m.titulo}</span>
      <span className="ml-1 shrink-0 tabular-nums">{m.total !== null && reloj(m.total - m.segundos)}</span>
      <Volume2 className="ml-2 size-4 shrink-0" strokeWidth={1.75} aria-hidden />
      <Slider value={volumen} alMover={(v) => haz({ tipo: "volumenMusica", volumen: v })} alSoltar={alBuscador} aria-label={t("musica.volumen")} className="w-16 shrink-0" />
    </div>
  );
}
