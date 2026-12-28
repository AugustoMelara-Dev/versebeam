// C · Guion. El sábado es una hoja que se lee de arriba abajo; lo que está
// abierto se despliega en su lugar. Abajo, siempre, lo que ve la iglesia.
import { ArrowDown, ArrowUp, EyeOff, FolderDown } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { cn } from "cn";
import lockup from "@/pieza/lockup.svg";
import { Button } from "@/components/ui/button";
import { enTiempo, lugar, nombre, nombrePunto, reloj, sigue, todas } from "./culto";
import type { Cosa } from "./datos";
import { Avance, Buscador, estadoDe, Fondos, Icono, Kbd, OtraPantalla, propsDeFila, Quitar, Resultados, Semana, Senal, Suena, TeclaMandar, Titulo } from "./piezas";
import { Monitor, Proyeccion } from "./proyeccion";
import type { Culto } from "./usarCulto";

function Desplegada({ c, cosa }: { c: Culto; cosa: Cosa }) {
  const { vivo, listo } = c.e;
  if (cosa.pantallas.length < 2 && !cosa.numero) return null;
  const foco = listo?.cosa.id === cosa.id ? listo.i : vivo?.cosa.id === cosa.id ? vivo.i : (cosa.tramo?.[0] ?? 0);
  const desde = cosa.tramo ? Math.max(0, Math.min(cosa.tramo[0], foco) - (foco < cosa.tramo[0] ? 1 : 0)) : 0;
  const hasta = cosa.tramo ? Math.max(cosa.tramo[1], foco) + 2 : cosa.pantallas.length;
  const verso = cosa.tipo === "biblia";
  return (
    <div className={cn("gap-1.5 pr-4 pb-4 pl-[60px]", verso ? "grid" : "grid grid-cols-2")}>
      {cosa.pantallas.slice(desde, hasta).map((p, k) => {
        const i = desde + k;
        const { vivo: v, listo: l, palabra, letra } = estadoDe(c.e, cosa.id, i);
        return (
          <div key={i} onClick={(ev) => { ev.stopPropagation(); c.haz({ a: "preparar", cosa, i }); }}
            className={cn("rounded-lg border border-linea bg-negro px-3.5 py-2.5 hover:border-linea2", v && "border-vivo/60", l && "border-listo/60", verso && "flex gap-4")}>
            <div className={cn("flex shrink-0 justify-between text-[13px]", verso ? "w-5 pt-0.5" : "mb-1", letra)}>
              <span>{p.rotulo}</span>{!verso && <span>{palabra}</span>}
            </div>
            <p className={cn("flex-1 font-serif text-[16.5px] leading-[1.42] whitespace-pre-line text-tinta", (v || l) && "text-blanco")}>{p.texto}</p>
            {verso && palabra && <span className={cn("shrink-0 text-[13px]", letra)}>{palabra}</span>}
          </div>
        );
      })}
    </div>
  );
}

function Renglon({ c, cosa, seccion, suelta, queda, alTocar }: {
  c: Culto; cosa: Cosa; seccion: number; suelta?: boolean; queda: boolean; alTocar: () => void;
}) {
  const { vivo, listo, palabra } = estadoDe(c.e, cosa.id);
  const fila = propsDeFila(c, cosa, seccion);
  const abierta = c.e.abierta?.id === cosa.id || queda;
  const caja = useRef<HTMLDivElement>(null);
  const aLaVista = c.e.abierta?.id === cosa.id && !queda;
  useEffect(() => {
    if (aLaVista) caja.current?.scrollIntoView({ block: "nearest" });
  }, [aLaVista, c.e.listo?.i]);
  return (
    <div ref={caja} {...(suelta ? {} : fila)} onClick={() => { alTocar(); fila.onClick(); }}
      className={cn("group/fila scroll-m-4 rounded-xl border border-transparent outline-none focus-visible:border-celeste", abierta ? "bg-caja" : "hover:bg-caja")}>
      <div className="flex h-12 items-center gap-4 px-4">
        <Icono cosa={cosa} className="size-[18px] w-7" />
        <span className={cn("flex-1 truncate text-[17px]", vivo || listo || abierta ? "font-semibold text-blanco" : "text-tinta")}>
          <Titulo cosa={cosa} />
          <span className="ml-3 text-sm font-normal text-tenue">{cosa.detalle}</span>
        </span>
        {!suelta && <Quitar c={c} cosa={cosa} />}
        {vivo ? <Senal tipo="vivo" /> : listo ? <Senal tipo="listo" /> : (
          <span className="text-sm tabular-nums text-tenue">{palabra ? palabra : cosa.segundos ? reloj(cosa.segundos) : ""}</span>
        )}
      </div>
      {abierta && <Desplegada c={c} cosa={cosa} />}
    </div>
  );
}

export function C({ c }: { c: Culto }) {
  const { e, haz } = c;
  const prox = sigue(e);
  const fijo = !e.vivo || e.negro || enTiempo(e.vivo.cosa);
  const lista = todas(e.programa);
  const vacio = lista.length === 0;
  // Un clic no pliega lo que ya estaba abierto: la fila tocada no se mueve
  // debajo del mouse. Se pliega con lo próximo que se haga por teclado.
  const [quedan, dejar] = useState<Cosa[]>([]);
  const tocada = useRef<string | null>(null);
  const alTocar = (id: string) => () => {
    tocada.current = id;
    dejar((q) => [...q, ...(e.abierta ? [e.abierta] : []), ...lista.filter((x) => x.id === id)]);
  };
  useEffect(() => {
    if (tocada.current !== e.abierta?.id) dejar([]);
    tocada.current = null;
  }, [e.abierta?.id]);
  const queda = (x: Cosa) => quedan.some((q) => q.id === x.id);
  const abiertas = [...(e.abierta ? [e.abierta] : []), ...quedan];
  const fuera = abiertas.filter((x, k) => !lista.some((y) => y.id === x.id) && abiertas.findIndex((y) => y.id === x.id) === k);
  return (
    <div className="grid h-full grid-cols-[230px_minmax(0,1fr)] grid-rows-[76px_minmax(0,1fr)_168px]">
      <div className="flex items-center px-6"><img src={lockup} alt="Versebeam" className="h-7 w-auto" /></div>
      <div className="flex items-center gap-4 pr-6">
        <Buscador c={c} grande avisa className="flex-1" />
        <Fondos c={c} />
      </div>

      <nav className="flex flex-col gap-0.5 px-3 pb-4">
        <p className="px-3 pb-2 font-semibold text-blanco">Sábado 2 de enero</p>
        {e.programa.map((s) => (
          <button key={s.nombre} type="button" onClick={() => document.getElementById(s.nombre)?.scrollIntoView({ block: "start" })}
            className="flex h-9 items-center justify-between rounded-lg px-3 text-tenue hover:bg-caja2 hover:text-blanco">
            {s.nombre}<span className="text-sm tabular-nums">{s.cosas.length || ""}</span>
          </button>
        ))}
        <span className="flex-1" />
        <Suena c={c} />
        {vacio && <Button variant="outline" onClick={() => haz({ a: "armar" })} className="mb-2">Repetir el sábado pasado</Button>}
        <Semana c={c}><Button variant="outline"><FolderDown strokeWidth={1.75} />Material de la semana</Button></Semana>
      </nav>

      {e.consulta && !e.exacta ? (
        <Resultados c={c} className="mr-6 mb-4 rounded-xl border border-linea bg-caja" />
      ) : (
        <main className="overflow-y-auto pr-6 pb-6">
          {vacio && !fuera.length && (
            <div className="px-4 pt-8 pb-10">
              <h1 className="font-serif text-[36px] leading-tight text-blanco">¿Qué va en el sábado?</h1>
              <p className="mt-2 max-w-[52ch] text-[17px] text-tenue">Escribí una cita, un himno o el nombre de un video. Con Ctrl L queda en el programa; con Enter sale en el proyector.</p>
            </div>
          )}
          {fuera.map((x) => <Renglon key={x.id} c={c} cosa={x} seccion={-1} suelta queda={queda(x)} alTocar={alTocar(x.id)} />)}
          {e.programa.map((s, k) => (
            <section key={s.nombre} id={s.nombre} className="mb-5"
              onDragOver={(ev) => ev.preventDefault()}
              onDrop={(ev) => { ev.preventDefault(); haz({ a: "mover", id: ev.dataTransfer.getData("text/plain"), antesDe: null, seccion: k }); }}>
              <h2 className="flex h-11 items-center gap-3 border-b border-linea px-4 text-blanco">
                <span className="font-serif text-xl">{s.nombre}</span><span className="tabular-nums text-tenue">{s.hora}</span>
              </h2>
              <div className="pt-1">
                {s.cosas.map((x) => <Renglon key={x.id} c={c} cosa={x} seccion={k} queda={queda(x)} alTocar={alTocar(x.id)} />)}
                {!s.cosas.length && <p className="px-4 py-3 text-tenue">Sin nada todavía</p>}
              </div>
            </section>
          ))}
        </main>
      )}

      <footer className="col-span-2 grid grid-cols-[auto_minmax(0,1fr)_minmax(0,1fr)_auto] items-center gap-5 border-t border-linea bg-caja px-6">
        <Monitor className={cn("h-[132px]", e.vivo && !e.negro && "border-vivo/60")}><Proyeccion punto={e.vivo} negro={e.negro} t={e.video.t} fondo={e.fondoVivo} /></Monitor>
        <div className="flex h-[132px] flex-col justify-between">
          <div className="flex h-6 items-center gap-3">
            {e.vivo && !e.negro ? <Senal tipo="vivo" /> : <Senal tipo="nada">En negro</Senal>}
            <span className="truncate font-semibold text-blanco">{e.vivo && nombrePunto(e.vivo)}</span>
          </div>
          <Avance c={c} />
          <div className="flex gap-2">
            <Button variant="outline" size="icon" disabled={fijo} aria-label="Anterior" onClick={() => haz({ a: "paso", paso: -1 })}><ArrowUp /></Button>
            <Button variant="outline" size="icon" disabled={fijo} aria-label="Siguiente" onClick={() => haz({ a: "paso", paso: 1 })}><ArrowDown /></Button>
            <Button variant="outline" className="flex-1" disabled={!e.vivo} aria-pressed={e.negro} onClick={() => haz({ a: e.negro ? "volver" : "apagar" })}><EyeOff strokeWidth={1.75} />{e.negro ? "Volver" : "Negro"}</Button>
          </div>
        </div>
        <div className="flex h-[132px] flex-col justify-between border-l border-linea pl-5">
          <div className="flex h-6 items-center gap-3">
            {e.listo ? <Senal tipo="listo" /> : <Senal tipo="nada" />}
            <span className="truncate font-semibold text-blanco">{e.listo && <Titulo cosa={e.listo.cosa} />}</span>
          </div>
          <div className="flex h-9 items-center gap-3 text-sm text-tenue">
            {e.listo ? <><span className="truncate">{lugar(e.listo)}</span><OtraPantalla c={c} /></> : prox ? (
              <><span className="truncate">Sigue {nombre(prox)}</span><Button variant="outline" size="sm" onClick={() => haz({ a: "delPrograma", paso: 1 })}>Dejar listo <Kbd>Ctrl ↓</Kbd></Button></>
            ) : "Escribí o elegí algo de la hoja."}
          </div>
          <Button size="lg" className="h-[42px]" disabled={!e.listo} onClick={() => haz({ a: "mandar" })}>
            Mandar <TeclaMandar si={!!e.listo} />
          </Button>
        </div>
        <Monitor className={cn("h-[132px]", e.listo ? "border-listo/60" : "border-dashed border-linea2 bg-transparent")}>
          {e.listo && <Proyeccion punto={e.listo} fondo={e.fondo} />}
        </Monitor>
      </footer>
    </div>
  );
}
