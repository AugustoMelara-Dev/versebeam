// Lo primero que se ve: qué se puede poner y cómo, sin armar nada antes.
import { BookOpen, ListChecks, type LucideIcon, Music, Music2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { haz, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { ELIGE, mandar } from "./clics";
import { Icono, Proyectar, Titulo } from "./piezas";
import { ConPlantilla, Novedad, Repetir, usarALaVista } from "./programa";
import { AvisoSemana } from "./semana";

const TARJETAS: [string, LucideIcon, "libros" | "himnos" | "canciones", string[]][] = [
  ["inicio.biblia", BookOpen, "libros", ["jn316", "no se turbe"]],
  ["inicio.himnos", Music, "himnos", ["h61", "grato es"]],
  ["inicio.canciones", Music2, "canciones", []],
];

export function Inicio() {
  const mostrados = usar("mostrados").slice(0, 4);
  const programa = usarALaVista();
  const hayFilas = usarDe("programa", (p) => p.some((s) => s.filas.length > 0));
  return (
    <div className="flex-1 overflow-y-auto px-8 py-6">
      <div className="mx-auto flex min-h-full max-w-[860px] flex-col justify-center">
        <h1 className="font-serif text-[32px] leading-tight text-blanco">{t("inicio.titulo")}</h1>
        <p className="mt-2 max-w-[62ch] text-[17px] text-tenue">{t("inicio.ayuda")}</p>
        <div className="mt-6 grid grid-cols-[repeat(auto-fit,minmax(190px,1fr))] gap-3">
          {TARJETAS.map(([clave, I, que, ejemplos]) => (
            <section key={clave} className="flex flex-col rounded-xl border border-linea bg-caja">
              <button type="button" onClick={() => haz({ tipo: "ver", que })} className="flex flex-1 flex-col items-start rounded-xl p-4 text-left transition-colors duration-100 hover:bg-caja2">
                <I className="size-6 text-celeste" strokeWidth={1.5} aria-hidden />
                <span className="mt-3 text-[17px] font-semibold text-blanco">{t(clave)}</span>
                <span className="mt-1 text-sm text-tenue">{t(`${clave}.ayuda`)}</span>
              </button>
              {ejemplos.length > 0 && (
                <div className="flex flex-wrap gap-1.5 px-4 pb-4">
                  {ejemplos.map((x) => (
                    <button key={x} type="button" onClick={() => haz({ tipo: "escribir", texto: x })} className="h-7 shrink-0 rounded-md border border-linea2 px-1.5 font-mono text-[13px] whitespace-nowrap text-tinta hover:border-gris hover:bg-caja2 hover:text-blanco">{x}</button>
                  ))}
                </div>
              )}
            </section>
          ))}
        </div>
        {mostrados.length > 0 && (
          <section className="mt-6" aria-label={t("lista.mostrados")}>
            <h2 className="mb-1 text-sm font-semibold text-tenue">{t("lista.mostrados")}</h2>
            {mostrados.map((c, i) => (
              <div key={i} {...ELIGE} onClick={() => haz({ tipo: "prepararMostrado", cual: i })} className="group/uno flex h-10 items-center gap-3 rounded-lg px-3 hover:bg-caja2">
                <Icono clase={c.clase} /><span className="flex-1 truncate text-tinta"><Titulo cosa={c} /></span>
                <Proyectar alTocar={() => { haz({ tipo: "prepararMostrado", cual: i }); mandar(); }} />
              </div>
            ))}
          </section>
        )}
        {!programa && (
          <div className="mt-6 flex flex-wrap items-center gap-2">
            <Button variant="outline" onClick={() => haz({ tipo: "verPrograma", si: true })}><ListChecks strokeWidth={1.75} />{t("inicio.programa")}</Button>
            {!hayFilas && <><ConPlantilla /><Repetir /></>}
            <AvisoSemana />
            <Novedad />
          </div>
        )}
      </div>
    </div>
  );
}
