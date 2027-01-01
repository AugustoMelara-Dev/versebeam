// El control desde un celular. Pasar y negro, con un toque; lo que pone algo en
// la pared, manteniendo apretado. Sin que nadie lo toque se duerme: en un bolsillo
// no manda nada.
import { cn } from "cn";
import { ArrowDown, ArrowUp, Eye, EyeOff, Music, Pause, Play, Search, Square, WifiOff, X } from "lucide-react";
import { type PointerEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { Button } from "@/components/ui/button";
import { CuadroDibujado, reloj, usarFalta } from "@/cuadro";
import { alCambiar, conectar, leer, type Ofrecida, usar } from "@/nucleo";
import { deQuien, Icono, Monitor, nombre, Senal, Titulo } from "@/panel/piezas";
import { cuando, pedir, usarConexion } from "@/red";
import { elegirIdioma, t } from "@/textos";
import { Pin } from "./pin";

/** Lo que hay que apretar para mandar. */
const MANTENER = 600;
/** Sin tocarlo este tiempo, se duerme. */
const DORMIR = 30_000;

let decir: (texto: string) => void = () => {};
/** Manda, y si no se cumplió dice por qué. */
const ordenar = (orden: object, hora = cuando()) => void pedir(orden, hora).then((e) => e !== null && decir(e || t("celular.sin_respuesta")));

function EnVivo() {
  const c = usar("celular");
  const { video: v, musica } = usar("tiempos");
  const cuenta = usarFalta(v?.fin ?? null, v?.falta ?? null);
  const monitor = usar("monitor");
  const fotograma = usar("fotograma");
  const alAire = !!c.vivo && !c.negro && c.presentando;
  const falta = c.vivo?.cosa.clase === "cuenta" ? cuenta : v && v.total !== null ? v.total - v.segundos : null;
  return (
    <section className="flex flex-col gap-3 px-4 pb-3">
      <div className="flex gap-4">
        <Monitor className={cn("w-[54%] max-w-[420px] shrink-0", alAire && "border-vivo/60")}>
          <div className={cn("absolute inset-0", !alAire && "opacity-25")}><CuadroDibujado cuadro={c.vivo ? monitor : null} fotograma={fotograma} /></div>
        </Monitor>
        <div className="flex flex-1 flex-col gap-1">
          {alAire ? <Senal tipo="vivo" /> : <Senal tipo="nada">{t("estado.en_negro")}</Senal>}
          <p className={cn("line-clamp-3 text-[17px] leading-tight", c.vivo ? "text-blanco" : "text-tenue")}>
            {c.presentando ? c.vivo && <Titulo cosa={c.vivo.cosa} /> : t("celular.no_presenta")}
          </p>
          {alAire && c.vivo!.lugar !== nombre(c.vivo!.cosa) && <p className="text-sm text-tenue tabular-nums">{c.vivo!.lugar}</p>}
          {v && falta !== null && <p className="text-tinta tabular-nums">{t("tiempo.faltan", reloj(falta))}</p>}
        </div>
      </div>
      <div className="grid grid-cols-2 gap-3">
        <Button variant="outline" className="h-14 text-base" disabled={!alAire || !c.vivo!.antes} onClick={() => ordenar({ tipo: "paso", paso: -1, cuadro: c.cuadro })}><ArrowUp />{t("anterior")}</Button>
        <Button className="h-14 text-base" disabled={!alAire || !c.vivo!.despues} onClick={() => ordenar({ tipo: "paso", paso: 1, cuadro: c.cuadro })}><ArrowDown />{t("siguiente")}</Button>
        <Button
          variant="outline" className={cn("h-12", !v && "col-span-2")} disabled={!c.vivo || c.negro}
          onClick={() => ordenar({ tipo: "negro" })}
        >
          <EyeOff strokeWidth={1.75} />{t("negro")}
        </Button>
        {v && (
          <Button variant="outline" className="h-12" disabled={!alAire} onClick={() => ordenar({ tipo: "pausa", cuadro: c.cuadro })}>
            {v.corre ? <Pause strokeWidth={1.75} /> : <Play strokeWidth={1.75} />}{t(v.corre ? "tiempo.pausar" : v.termino ? "tiempo.de_nuevo" : "tiempo.seguir")}
          </Button>
        )}
        {c.negro && c.vivo && c.presentando && (
          <Mantener orden={{ tipo: "volver", cuadro: c.cuadro }} className="col-span-2 min-h-12 justify-center">
            <Eye className="relative size-5" strokeWidth={1.75} /><span className="relative font-semibold text-blanco">{t("celular.volver")}</span>
          </Mantener>
        )}
      </div>
      {musica && (
        <div className="flex items-center gap-3">
          <Music className="size-5 shrink-0 text-tenue" strokeWidth={1.75} />
          <span className="flex-1 truncate text-tinta">{musica.titulo}</span>
          <Button variant="outline" className="h-12" onClick={() => ordenar({ tipo: "pararMusica" })}><Square strokeWidth={1.75} />{t("musica.parar")}</Button>
        </div>
      )}
    </section>
  );
}

/** Lo que puede poner algo en la pared se aprieta un momento. Moverse, soltar
 *  antes o que la lista se corra lo cancela. Sale lo que estaba escrito al
 *  empezar a apretar. */
function Mantener({ orden, className, children }: { orden: object; className?: string; children: ReactNode }) {
  const [aprieta, apretar] = useState(false);
  const desde = useRef<{ x: number; y: number; reloj: number } | null>(null);
  const soltar = () => {
    if (desde.current) clearTimeout(desde.current.reloj);
    desde.current = null;
    apretar(false);
  };
  useEffect(() => soltar, []);
  const empezar = (ev: PointerEvent) => {
    if (ev.button || !ev.isPrimary) return;
    const espera = window.setTimeout(() => {
      soltar();
      navigator.vibrate?.(40);
      ordenar(orden);
    }, MANTENER);
    desde.current = { x: ev.clientX, y: ev.clientY, reloj: espera };
    apretar(true);
  };
  return (
    <button
      type="button" onPointerDown={empezar} onPointerUp={soltar} onPointerCancel={soltar} onPointerLeave={soltar}
      onPointerMove={(ev) => desde.current && Math.hypot(ev.clientX - desde.current.x, ev.clientY - desde.current.y) > 12 && soltar()}
      className={cn("relative flex w-full touch-pan-y items-center gap-3 overflow-hidden rounded-lg border border-linea bg-caja px-3 py-2 text-left", className)}
    >
      <i className={cn("absolute inset-0 origin-left bg-linea2", aprieta ? "scale-x-100 transition-transform ease-linear" : "scale-x-0")} style={aprieta ? { transitionDuration: `${MANTENER}ms` } : undefined} />
      {children}
    </button>
  );
}

function Fila({ o, orden, como, sigue }: { o: Ofrecida; orden: object; como: "vivo" | "negro" | ""; sigue: boolean }) {
  return (
    <Mantener orden={orden} className="min-h-14">
      <Icono clase={o.clase} className="relative" />
      <span className="relative flex-1">
        <span className="line-clamp-2 leading-tight text-blanco"><Titulo cosa={o} /></span>
        {o.texto && <span className="line-clamp-1 text-sm text-tenue">{o.texto}</span>}
      </span>
      {como === "vivo" ? <Senal tipo="vivo" /> : como === "negro" ? <Senal tipo="nada">{t("estado.en_negro")}</Senal> : sigue && <span className="relative text-sm text-tenue">{t("sigue")}</span>}
    </Mantener>
  );
}

/** Oración, sermón: se ve para no perderse, y no se aprieta. */
function Momento({ o, ahora, sigue }: { o: Ofrecida; ahora: boolean; sigue: boolean }) {
  return (
    <div data-momento className="flex min-h-10 items-center gap-3 px-3 py-1">
      <Icono clase={o.clase} />
      <span className={cn("line-clamp-2 flex-1 leading-tight", ahora ? "text-blanco" : "text-tinta")}>{nombre(o)}{deQuien(o) && <span className="text-sm text-tenue"> · {deQuien(o)}</span>}</span>
      {(ahora || sigue) && <span className={cn("text-sm", ahora ? "font-semibold text-blanco" : "text-tenue")}>{t(ahora ? "momento.ahora" : "sigue")}</span>}
    </div>
  );
}

function Programa() {
  const { vivo, sigue, momento, negro, presentando } = usar("celular");
  const secciones = usar("ofrecidas").filter(([, f]) => f.length);
  if (!secciones.length) return <p className="py-6 text-center text-tenue">{t("celular.programa_vacio")}</p>;
  return secciones.map(([titulo, filas], k) => (
    <section key={k} className="flex flex-col gap-2 pb-3">
      <h2 className="pt-1 font-semibold text-blanco">{titulo}</h2>
      {filas.map((o) => o.clase === "momento" ? <Momento key={o.id} o={o} ahora={momento === o.id} sigue={sigue === o.id} /> : <Fila key={o.id} o={o} orden={{ tipo: "fila", id: o.id, huella: o.huella }} como={vivo?.fila !== o.id ? "" : negro || !presentando ? "negro" : "vivo"} sigue={sigue === o.id && vivo?.fila !== o.id} />)}
    </section>
  ));
}

function Encontrado({ consulta }: { consulta: string }) {
  const [hay, poner] = useState<{ de: string; hay: Ofrecida[]; mal: string }>({ de: "", hay: [], mal: "" });
  useEffect(() => {
    const corta = new AbortController();
    fetch(`/buscar?q=${encodeURIComponent(consulta)}`, { signal: corta.signal }).then(
      async (r) => poner({ de: consulta, hay: r.ok ? ((await r.json()) as Ofrecida[]) : [], mal: r.ok ? "" : await r.text() }),
      () => {},
    );
    return () => corta.abort();
  }, [consulta]);
  if (!hay.hay.length) return hay.de === consulta && <p className="py-6 text-center text-tenue">{hay.mal || t("celular.nada")}</p>;
  return (
    <div className="flex flex-col gap-2">
      {hay.hay.map((o, cual) => <Fila key={`${cual}${o.huella}`} o={o} orden={{ tipo: "hallado", consulta: hay.de, cual, huella: o.huella }} como="" sigue={false} />)}
    </div>
  );
}

function Control() {
  const cortada = usarConexion() !== "bien";
  const [consulta, escribir] = useState("");
  const [aviso, avisar] = useState<string | null>(null);
  const [duerme, dormir] = useState(false);
  decir = avisar;
  useEffect(() => {
    if (!aviso) return;
    const r = setTimeout(() => avisar(null), 6000);
    return () => clearTimeout(r);
  }, [aviso]);
  useEffect(() => {
    let r = 0;
    const otra = () => {
      clearTimeout(r);
      r = window.setTimeout(() => dormir(true), DORMIR);
    };
    const tapada = () => document.visibilityState === "hidden" && dormir(true);
    otra();
    for (const e of ["pointerdown", "keydown", "scroll"]) addEventListener(e, otra, { capture: true, passive: true });
    document.addEventListener("visibilitychange", tapada);
    return () => clearTimeout(r);
  }, []);
  return (
    <div className="flex h-full flex-col pt-[env(safe-area-inset-top)]">
      <header className="flex h-12 shrink-0 items-center gap-3 px-4">
        <span className="flex-1 truncate font-semibold text-blanco">{usar("celular").iglesia || "Versebeam"}</span>
      </header>
      <div className={cn("contents", cortada && "[&_button]:pointer-events-none [&_section]:opacity-60")}>
        <EnVivo />
        <div className="flex min-h-0 flex-1 flex-col border-t border-linea">
          <label className="mx-4 mt-3 mb-2 flex h-12 shrink-0 items-center gap-3 rounded-lg border border-linea2 px-3 focus-within:border-celeste">
            <Search className="size-5 text-gris" strokeWidth={1.75} />
            <input
              value={consulta} onChange={(ev) => escribir(ev.target.value)} placeholder={t("celular.buscar.ayuda")} aria-label={t("celular.buscar")}
              autoComplete="off" autoCapitalize="none" spellCheck={false} enterKeyHint="search" maxLength={120} className="h-full flex-1 bg-transparent text-base text-blanco outline-none select-text placeholder:text-tenue"
            />
            {consulta && <Button variant="ghost" size="icon-sm" aria-label={t("buscar.borrar")} onClick={() => escribir("")}><X /></Button>}
          </label>
          <p className="shrink-0 px-4 pb-2 text-sm text-tenue">{t("celular.mantener")}</p>
          <div className="flex-1 overflow-y-auto overscroll-contain px-4 pb-[max(12px,env(safe-area-inset-bottom))]">
            {consulta.trim() ? <Encontrado consulta={consulta.trim()} /> : <Programa />}
          </div>
        </div>
      </div>
      {(cortada || aviso) && (
        <p role="alert" className="fixed inset-x-3 bottom-4 z-10 flex items-center gap-3 rounded-lg border border-aviso/60 bg-caja2 p-4 text-aviso">
          {cortada && <WifiOff className="size-5 shrink-0" strokeWidth={1.75} />}{cortada ? t("celular.sin_conexion") : aviso}
        </p>
      )}
      {duerme && (
        // El toque que lo despierta no hace otra cosa.
        <button type="button" onClick={() => dormir(false)} className="fixed inset-0 z-20 flex flex-col items-center justify-center gap-2 bg-negro/95 px-8 text-center">
          <span className="font-serif text-3xl text-blanco">{t("celular.dormido")}</span>
          <span className="text-tenue">{t("celular.dormido.ayuda")}</span>
        </button>
      )}
    </div>
  );
}

let listo = false;
function Celular() {
  const c = usarConexion();
  if (c === "pin") return <Pin />;
  return listo ? <Control /> : null;
}

elegirIdioma(navigator.language.startsWith("en") ? "en" : "es");
const raiz = createRoot(document.getElementById("raiz")!);
document.addEventListener("contextmenu", (ev) => ev.preventDefault());
raiz.render(<Celular />);
conectar(["celular", "ofrecidas", "monitor", "tiempos", "fotograma"], () => {
  const idioma = () => elegirIdioma(leer("celular").idioma);
  idioma();
  alCambiar("celular", idioma);
  listo = true;
  raiz.render(<Celular key="listo" />);
});
