// A · Mesa. Tres zonas fijas: el programa, lo que se lee y lo que ve la iglesia.
import { ArrowDown, ArrowUp, EyeOff, FolderDown } from "lucide-react";
import { useEffect, useRef } from "react";
import { cn } from "cn";
import icono from "@/pieza/icono.svg";
import { Button } from "@/components/ui/button";
import { enTiempo, lugar, nombrePunto, reloj, sigue, todas } from "./culto";
import type { Cosa } from "./datos";
import { Aviso, Avance, Buscador, estadoDe, Fondos, Icono, Kbd, OtraPantalla, propsDeFila, Quitar, Resultados, Semana, Senal, Suena, TeclaMandar, Titulo } from "./piezas";
import { Monitor, Proyeccion } from "./proyeccion";
import type { Culto } from "./usarCulto";

function Fila({ c, cosa, seccion }: { c: Culto; cosa: Cosa; seccion: number }) {
  const { vivo, listo, palabra, letra } = estadoDe(c.e, cosa.id);
  return (
    <div
      {...propsDeFila(c, cosa, seccion)}
      className={cn(
        "group/fila relative flex h-9 items-center gap-2.5 rounded-lg border border-transparent px-2.5 hover:bg-caja2 outline-none focus-visible:border-celeste",
        (vivo || listo) && "bg-caja2",
      )}
    >
      {(vivo || listo) && <i className={cn("absolute inset-y-2 left-0 w-[3px] rounded-full", vivo ? "bg-vivo" : "bg-listo")} />}
      <Icono cosa={cosa} />
      <span className={cn("flex-1 truncate", vivo || listo ? "text-blanco" : "text-tinta")}>
        <Titulo cosa={cosa} />
      </span>
      <Quitar c={c} cosa={cosa} />
      <span className={cn("shrink-0 text-[13px] tabular-nums", letra)}>
        {palabra ? palabra : cosa.segundos ? reloj(cosa.segundos) : ""}
      </span>
    </div>
  );
}

function Programa({ c }: { c: Culto }) {
  const vacio = todas(c.e.programa).length === 0;
  return (
    <aside className="flex flex-col border-r border-linea bg-caja">
      <div className="flex-1 overflow-y-auto p-3">
        {c.e.programa.map((s, k) => (
          <section
            key={s.nombre} className="mb-4"
            onDragOver={(ev) => ev.preventDefault()}
            onDrop={(ev) => { ev.preventDefault(); c.haz({ a: "mover", id: ev.dataTransfer.getData("text/plain"), antesDe: null, seccion: k }); }}
          >
            <h2 className="flex h-8 items-center gap-2 px-2.5 text-sm font-semibold text-blanco">
              {s.nombre}<span className="font-normal tabular-nums text-tenue">{s.hora}</span>
            </h2>
            {s.cosas.map((x) => <Fila key={x.id} c={c} cosa={x} seccion={k} />)}
            {!s.cosas.length && <p className="px-2.5 text-sm text-tenue">Sin nada todavía</p>}
          </section>
        ))}
      </div>
      <div className="grid gap-2 border-t border-linea p-3">
        {vacio && <Button variant="outline" onClick={() => c.haz({ a: "armar" })}>Repetir el sábado pasado</Button>}
        <Semana c={c}><Button variant="outline"><FolderDown strokeWidth={1.75} />Material de la semana</Button></Semana>
      </div>
    </aside>
  );
}

function Pagina({ c }: { c: Culto }) {
  const { abierta, vivo, listo, consulta, exacta } = c.e;
  const caja = useRef<HTMLDivElement>(null);
  const mira = listo && listo.cosa === abierta ? listo : vivo && vivo.cosa === abierta ? vivo : null;
  useEffect(() => {
    caja.current?.querySelector(`[data-i="${mira?.i ?? 0}"]`)?.scrollIntoView({ block: mira && mira.i > 1 ? "center" : "nearest" });
  }, [abierta?.id, mira?.i]);

  if (consulta && !exacta) return <Resultados c={c} className="flex-1" />;
  if (!abierta)
    return (
      <div className="flex flex-1 flex-col justify-center px-[12%]">
        <h1 className="font-serif text-[34px] leading-tight text-blanco">Escribí lo que pide el pastor.</h1>
        <p className="mt-2 max-w-[46ch] text-[17px] text-tenue">Se ve acá primero. La iglesia lo ve recién cuando apretás Enter.</p>
        <div className="mt-7 grid max-w-[460px] gap-1">
          {[["jn316", "Juan 3:16"], ["h331", "El himno 331"], ["no se turbe", "Un versículo por lo que dice"], ["misionero", "Un video del programa"]].map(([q, d]) => (
            <button key={q} type="button" onClick={() => c.haz({ a: "escribir", texto: q! })}
              className="flex h-11 items-center gap-4 rounded-lg border border-linea bg-caja px-3.5 text-left hover:border-linea2 hover:bg-caja2">
              <span className="w-28 font-mono text-[15px] text-blanco">{q}</span><span className="text-tenue">{d}</span>
            </button>
          ))}
        </div>
      </div>
    );
  if (vivo?.cosa === abierta && enTiempo(abierta)) {
    const total = abierta.segundos ?? 0;
    return (
      <div className="flex flex-1 flex-col justify-center px-[12%]">
        <h1 className="font-serif text-[27px] text-blanco">{abierta.titulo}</h1>
        <p className="mt-3 text-[clamp(110px,13vw,200px)] leading-none font-semibold tracking-tight tabular-nums text-blanco">{reloj(total - c.e.video.t)}</p>
        <p className="mt-4 text-[17px] tabular-nums text-tenue">
          {c.e.negro ? "En pausa y en negro" : c.e.video.corre ? "Falta para que termine" : "En pausa"} · va por {reloj(c.e.video.t)} de {reloj(total)}
        </p>
      </div>
    );
  }
  const una = abierta.pantallas.length === 1 && !abierta.numero && !abierta.tramo;
  return (
    <>
      <header className="flex items-baseline gap-4 px-8 pt-6 pb-3">
        <h1 className="font-serif text-[27px] leading-tight text-blanco">
          {abierta.numero && <span className="mr-3 text-tenue">{abierta.numero}</span>}
          {abierta.titulo}
        </h1>
        <span className="flex-1 truncate text-right text-sm text-tenue">{abierta.detalle}</span>
      </header>
      {una ? (
        <div className="flex-1 px-8 pb-6">
          <Monitor className="max-w-[640px]">
            <Proyeccion punto={{ cosa: abierta, i: 0, parte: 0 }} fondo={c.e.fondo} t={0} />
          </Monitor>
          <p className="mt-3 text-sm text-tenue">
            {abierta.segundos ? `Dura ${reloj(abierta.segundos)}. ` : ""}
            {abierta.tipo === "video" && "Empieza desde el principio al mandarlo."}
          </p>
        </div>
      ) : (
        <div ref={caja} className="flex-1 overflow-y-auto px-5 pb-6">
          {abierta.pantallas.map((p, i) => {
            const { vivo: v, listo: l, palabra, letra } = estadoDe(c.e, abierta.id, i);
            const enTramo = l || (listo?.cosa === abierta && abierta.tramo && i >= abierta.tramo[0] && i <= abierta.tramo[1]);
            return (
              <div key={i} data-i={i} onClick={() => c.haz({ a: "preparar", cosa: abierta, i })}
                className={cn("relative flex gap-4 rounded-lg px-3 py-[7px] hover:bg-caja2", (v || enTramo) && "bg-caja2")}>
                {(v || l) && <i className={cn("absolute inset-y-2 left-0 w-[3px] rounded-full", v ? "bg-vivo" : "bg-listo")} />}
                <span className={cn("shrink-0 pt-[3px] text-[13px] tabular-nums", abierta.numero ? "w-[72px]" : "w-5 text-right", letra)}>{p.rotulo}</span>
                <span className={cn("flex-1 font-serif text-[17.5px] leading-[1.45] whitespace-pre-line min-[1600px]:text-[21px]", v || l ? "text-blanco" : "text-tinta")}>{p.texto}</span>
                {palabra && <span className={cn("shrink-0 pt-[3px] text-[13px]", letra)}>{palabra}</span>}
              </div>
            );
          })}
        </div>
      )}
    </>
  );
}

export function A({ c }: { c: Culto }) {
  const { e, haz } = c;
  const prox = sigue(e);
  const fijo = !e.vivo || e.negro || enTiempo(e.vivo.cosa);
  return (
    <div className="grid h-full grid-cols-[272px_minmax(0,1fr)_clamp(392px,31vw,600px)] grid-rows-[60px_minmax(0,1fr)]">
      <div className="flex items-center gap-3 border-r border-b border-linea bg-caja px-4">
        <img src={icono} alt="Versebeam" className="size-7" />
        <span className="font-semibold text-blanco">Sábado 2 de enero</span>
      </div>
      <div className="flex items-center border-b border-linea px-5"><Buscador c={c} className="flex-1" /></div>
      <div className="flex items-center justify-end border-b border-l border-linea bg-caja px-4">
        <Fondos c={c} />
      </div>

      <Programa c={c} />

      <main className="flex flex-col">
        <Pagina c={c} />
        <footer className="flex h-11 shrink-0 items-center gap-5 border-t border-linea px-5 text-sm text-tenue">
          {e.aviso ? <Aviso c={c} className="flex-1" /> : (
            <>
              <span className="flex items-center gap-2"><Kbd>Ctrl ↓</Kbd> lo que sigue</span>
              <span className="flex items-center gap-2"><Kbd>Ctrl L</Kbd> al programa</span>
              <span className="flex items-center gap-2"><Kbd>Esc</Kbd> negro</span>
            </>
          )}
          {!e.aviso && <span className="flex-1" />}
          <Suena c={c} />
        </footer>
      </main>

      <aside className="flex flex-col border-l border-linea bg-caja p-4">
        <div className="flex h-6 items-center gap-3">
          {e.vivo && !e.negro ? <Senal tipo="vivo" /> : <Senal tipo="nada">En negro</Senal>}
          <span className="truncate text-tenue">{e.vivo && nombrePunto(e.vivo)}</span>
        </div>
        <Monitor className={cn("mt-2.5", e.vivo && !e.negro && "border-vivo/60")}><Proyeccion punto={e.vivo} negro={e.negro} t={e.video.t} fondo={e.fondoVivo} /></Monitor>
        <Avance c={c} className="mt-1.5" />
        <div className="mt-1.5 grid grid-cols-3 gap-2">
          <Button variant="outline" disabled={fijo} onClick={() => haz({ a: "paso", paso: -1 })}><ArrowUp />Anterior</Button>
          <Button variant="outline" disabled={fijo} onClick={() => haz({ a: "paso", paso: 1 })}><ArrowDown />Siguiente</Button>
          <Button variant="outline" disabled={!e.vivo} aria-pressed={e.negro} onClick={() => haz({ a: e.negro ? "volver" : "apagar" })}><EyeOff strokeWidth={1.75} />{e.negro ? "Volver" : "Negro"}</Button>
        </div>

        <div className="mt-auto border-t border-linea pt-4">
          <div className="flex h-6 items-center">{e.listo ? <Senal tipo="listo" /> : <Senal tipo="nada" />}</div>
          <div className="mt-2.5 flex h-[clamp(104px,19vh,220px)] gap-4">
            {e.listo ? (
              <>
                <Monitor className="h-full shrink-0 border-listo/60"><Proyeccion punto={e.listo} fondo={e.fondo} /></Monitor>
                <div className="flex-1">
                  <p className="line-clamp-3 font-semibold text-blanco"><Titulo cosa={e.listo.cosa} /></p>
                  <p className="mt-0.5 mb-2 line-clamp-2 text-sm text-tenue">{lugar(e.listo)}</p>
                  <OtraPantalla c={c} />
                </div>
              </>
            ) : (
              <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-linea2 px-5 text-center">
                {prox ? (
                  <>
                    <p className="text-tenue">Sigue <span className="text-blanco"><Titulo cosa={prox} /></span></p>
                    <Button variant="outline" size="sm" onClick={() => haz({ a: "delPrograma", paso: 1 })}>Dejar listo <Kbd>Ctrl ↓</Kbd></Button>
                  </>
                ) : (
                  <p className="text-tenue">Escribí una cita o elegí algo del programa.</p>
                )}
              </div>
            )}
          </div>
          <Button size="lg" className="mt-4 w-full" disabled={!e.listo} onClick={() => haz({ a: "mandar" })}>
            Mandar al proyector
            <TeclaMandar si={!!e.listo} />
          </Button>
        </div>
      </aside>
    </div>
  );
}

