// B · Dos pantallas. Lo que preparo a la izquierda, lo que ve la iglesia a la
// derecha y un solo botón en el medio. El sábado va debajo, en columnas.
import { ArrowDown, ArrowRight, ArrowUp, EyeOff, FolderDown } from "lucide-react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { enTiempo, lugar, nombre, nombrePunto, reloj, sigue, todas } from "./culto";
import type { Cosa } from "./datos";
import { Avance, Buscador, estadoDe, Fondos, Icono, Kbd, OtraPantalla, propsDeFila, Quitar, Resultados, Semana, Senal, Suena, TeclaMandar, Titulo } from "./piezas";
import { Monitor, Proyeccion } from "./proyeccion";
import type { Culto } from "./usarCulto";

function Ficha({ c, cosa, seccion }: { c: Culto; cosa: Cosa; seccion: number }) {
  const { vivo, listo, palabra, letra } = estadoDe(c.e, cosa.id);
  return (
    <div
      {...propsDeFila(c, cosa, seccion)}
      className={cn(
        "group/fila flex h-[35px] items-center gap-2.5 rounded-lg border border-transparent px-2.5 hover:bg-caja2 outline-none focus-visible:border-celeste",
        vivo && "border-vivo/50 bg-caja2", listo && "border-listo/50 bg-caja2",
      )}
    >
      <Icono cosa={cosa} />
      <span className={cn("flex-1 truncate", (vivo || listo) && "text-blanco")}><Titulo cosa={cosa} /></span>
      <Quitar c={c} cosa={cosa} />
      <span className={cn("text-[13px] tabular-nums ", letra)}>
        {palabra ? palabra : cosa.segundos ? reloj(cosa.segundos) : ""}
      </span>
    </div>
  );
}

/** Las pantallas de lo que está listo: se elige por cuál empezar. */
function Tira({ c }: { c: Culto }) {
  const { listo } = c.e;
  if (!listo || listo.cosa.pantallas.length < 2)
    return <div className="flex h-9 items-center text-sm text-tenue">{listo ? lugar(listo) : ""}</div>;
  const largo = listo.cosa.tipo === "biblia";
  const desde = largo ? Math.max(0, Math.min(listo.i - 3, listo.cosa.pantallas.length - 9)) : 0;
  return (
    <div className="flex h-9 items-center gap-1.5">
      <span className="mr-1 shrink-0 text-sm text-tenue">{largo ? "Versículo" : "Empieza en"}</span>
      {listo.cosa.pantallas.slice(desde, desde + 9).map((p, k) => (
        <button key={k} type="button" aria-pressed={desde + k === listo.i}
          onClick={() => c.haz({ a: "preparar", cosa: listo.cosa, i: desde + k })}
          className="h-8 min-w-8 truncate rounded-md border border-linea px-2 text-sm text-tenue tabular-nums hover:border-linea2 hover:text-blanco aria-pressed:border-celeste aria-pressed:text-blanco">
          {p.rotulo}
        </button>
      ))}
      <span className="flex-1" />
      <OtraPantalla c={c} />
    </div>
  );
}

export function B({ c }: { c: Culto }) {
  const { e, haz } = c;
  const prox = sigue(e);
  const fijo = !e.vivo || e.negro || enTiempo(e.vivo.cosa);
  const vacio = todas(e.programa).length === 0;
  return (
    <div className="flex h-full flex-col gap-4 p-5 pt-4">
      {/* El ancho lo limita el alto: abajo siempre entra el programa. */}
      <div className="grid shrink-0 grid-cols-[minmax(0,calc((100vh-466px)*1.778))_minmax(150px,1fr)_minmax(0,calc((100vh-466px)*1.778))] gap-x-5">
        <div className="flex h-7 items-center gap-3">
          {e.listo ? <Senal tipo="listo" /> : <Senal tipo="nada" />}
          <span className="truncate text-blanco">{e.listo && <Titulo cosa={e.listo.cosa} />}</span>
        </div>
        <span />
        <div className="flex h-7 items-center gap-3">
          {e.vivo && !e.negro ? <Senal tipo="vivo" /> : <Senal tipo="nada">En negro</Senal>}
          <span className="truncate text-blanco">{e.vivo && nombrePunto(e.vivo)}</span>
          <span className="flex-1" />
          <Suena c={c} />
        </div>

        <Monitor className={cn("mt-1", e.listo ? "border-listo/60" : "border-dashed border-linea2 bg-transparent")}>
          {e.listo ? <Proyeccion punto={e.listo} fondo={e.fondo} /> : (
            <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center">
              {prox ? (
                <>
                  <span className="text-tenue">Sigue en el programa: <b className="font-semibold text-blanco">{nombre(prox)}</b></span>
                  <Button variant="outline" onClick={() => haz({ a: "delPrograma", paso: 1 })}>Dejar listo <Kbd>Ctrl ↓</Kbd></Button>
                </>
              ) : (
                <>
                  <span className="text-xl font-semibold text-blanco">Acá se ve antes de mandarlo</span>
                  <span className="max-w-[36ch] text-tenue">Escribí abajo una cita, un himno o unas palabras. La iglesia no ve nada hasta que apretás Enter.</span>
                </>
              )}
            </div>
          )}
        </Monitor>
        <div className="mt-1 flex flex-col justify-center">
          <Button disabled={!e.listo} onClick={() => haz({ a: "mandar" })} className="mx-auto h-[104px] w-full max-w-[200px] flex-col gap-2 rounded-xl text-lg">
            <span className="flex items-center gap-2">Mandar <ArrowRight className="size-5" /></span>
            <TeclaMandar si={!!e.listo} className="h-6 px-2.5 text-xs" />
          </Button>
        </div>
        <Monitor className={cn("mt-1", e.vivo && !e.negro && "border-vivo/60")}><Proyeccion punto={e.vivo} negro={e.negro} t={e.video.t} fondo={e.fondoVivo} /></Monitor>

        <div className="mt-2.5"><Tira c={c} /></div>
        <span />
        <div className="mt-2.5 flex items-center gap-3">
          <Avance c={c} className="flex-1" />
          <Button variant="outline" size="icon" disabled={fijo} aria-label="Anterior" onClick={() => haz({ a: "paso", paso: -1 })}><ArrowUp /></Button>
          <Button variant="outline" size="icon" className="-ml-1.5" disabled={fijo} aria-label="Siguiente" onClick={() => haz({ a: "paso", paso: 1 })}><ArrowDown /></Button>
          <Button variant="outline" className="w-[104px]" disabled={!e.vivo} aria-pressed={e.negro} onClick={() => haz({ a: e.negro ? "volver" : "apagar" })}><EyeOff strokeWidth={1.75} />{e.negro ? "Volver" : "Negro"}</Button>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-3">
        <Buscador c={c} grande avisa className="flex-1" />
        <Fondos c={c} />
      </div>

      {e.consulta && !e.exacta ? (
        <Resultados c={c} className="flex-1 rounded-xl border border-linea bg-caja" />
      ) : (
        <div className="grid min-h-0 flex-1 grid-cols-3 gap-4">
          {e.programa.map((s, k) => (
            <section key={s.nombre} className="flex min-h-0 flex-col rounded-xl border border-linea bg-caja"
              onDragOver={(ev) => ev.preventDefault()}
              onDrop={(ev) => { ev.preventDefault(); haz({ a: "mover", id: ev.dataTransfer.getData("text/plain"), antesDe: null, seccion: k }); }}>
              <h2 className="flex h-10 shrink-0 items-center gap-2 border-b border-linea px-4 font-semibold text-blanco">
                {s.nombre}<span className="font-normal tabular-nums text-tenue">{s.hora}</span>
                <span className="flex-1" />
                {k === 0 && <Semana c={c}><Button variant="ghost" size="sm" className="-mr-2"><FolderDown strokeWidth={1.75} />Material de la semana</Button></Semana>}
                {k === 1 && vacio && <Button variant="ghost" size="sm" className="-mr-2" onClick={() => haz({ a: "armar" })}>Repetir el sábado pasado</Button>}
              </h2>
              <div className="flex-1 overflow-y-auto p-1.5">
                {s.cosas.map((x) => <Ficha key={x.id} c={c} cosa={x} seccion={k} />)}
                {!s.cosas.length && <p className="p-2.5 text-sm text-tenue">Sin nada todavía</p>}
              </div>
            </section>
          ))}
        </div>
      )}
    </div>
  );
}
