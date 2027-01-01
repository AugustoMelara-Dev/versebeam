// El material de la semana: se propone y nunca entra solo.
import { cn } from "cn";
import { CalendarCheck, Check, ChevronDown, FolderOpen, X } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Botones, Cuerpo, Dialogo } from "@/components/ui/dialogo";
import { Menu, Eleccion } from "@/components/ui/menu";
import { haz, type Propuesta, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { abrir, cerrar } from "./dialogos";
import { BotonDibujo, Icono, nombre } from "./piezas";

/** Un renglón al pie del programa: hay algo de esta semana. */
export function AvisoSemana() {
  const nuevas = usarDe("semana", (s) => s.nuevas);
  if (!nuevas) return null;
  return (
    <div className="flex items-center gap-1">
      <Button variant="outline" className="flex-1 justify-start" onClick={() => abrir({ que: "semana" })}>
        <CalendarCheck strokeWidth={1.75} /><span className="truncate">{t("semana")}</span>
        <span className="ml-auto text-tenue tabular-nums">{nuevas}</span>
      </Button>
      <BotonDibujo icono={X} nombre={t("semana.no")} lado="top" onClick={() => haz({ tipo: "noSemana" })} />
    </div>
  );
}

function Renglon({ p, si, seccion, secciones, alElegir, alMover }: {
  p: Propuesta; si: boolean; seccion: number; secciones: string[]; alElegir: () => void; alMover: (k: number) => void;
}) {
  return (
    <div className={cn("flex min-h-12 items-center gap-3 rounded-lg border border-transparent pr-2 pl-3 hover:bg-caja2", si && "bg-caja2")}>
      <button type="button" role="checkbox" aria-checked={si} onClick={alElegir} className="flex flex-1 items-center gap-3 rounded-md py-1.5 text-left">
        <i className={cn("grid size-5 shrink-0 place-items-center rounded border", si ? "border-blanco bg-blanco text-negro" : "border-gris")}>
          {si && <Check className="size-3.5" strokeWidth={3} />}
        </i>
        <Icono clase={p.clase} />
        <span className="flex-1">
          <span className={cn("line-clamp-2 leading-tight break-words", si ? "text-blanco" : "text-tinta")}>{nombre(p)}</span>
          <span className="text-[13px] text-tenue">{p.porque}</span>
        </span>
      </button>
      <Menu align="end" boton={<Button variant="ghost" size="sm" className="max-w-44" aria-label={t("semana.seccion", nombre(p))}><span className="truncate">{secciones[seccion]}</span><ChevronDown strokeWidth={1.75} /></Button>}>
        {secciones.map((s, k) => <Eleccion key={k} si={k === seccion} onSelect={() => alMover(k)}>{s}</Eleccion>)}
      </Menu>
    </div>
  );
}

const GRUPOS = ["informativo", "repaso", "promocion", "probad", "otro"] as const;

export function Semana() {
  const { carpeta, propia, propuestas } = usar("semana");
  const secciones = usar("programa").map((s) => s.nombre);
  // Solo lo que se tocó: lo demás sigue como se propone, aunque llegue otra cosa.
  const [tocadas, tocar] = useState<Record<string, { si?: boolean; seccion?: number }>>({});
  useEffect(() => haz({ tipo: "verSemana" }), []);
  const de = (p: Propuesta) => ({ si: tocadas[p.id]?.si ?? p.elegida, seccion: tocadas[p.id]?.seccion ?? p.seccion });
  const cambiar = (p: Propuesta, x: { si?: boolean; seccion?: number }) => tocar((antes) => ({ ...antes, [p.id]: { ...antes[p.id], ...x } }));
  const elegidas = propuestas.filter((p) => de(p).si);
  return (
    <Dialogo titulo={t("semana")} ayuda={t("semana.ayuda")} alCerrar={cerrar} className="w-[640px]"
      onOpenAutoFocus={(ev) => { ev.preventDefault(); (ev.currentTarget as HTMLElement).focus(); }}>
      <Cuerpo className="gap-5">
        {!propuestas.length && (
          <div>
            <p className="text-[17px] text-blanco">{t("semana.nada")}</p>
            <p className="mt-1.5 text-tenue">{t("semana.nada_ayuda")}</p>
          </div>
        )}
        {GRUPOS.map((g) => {
          const suyas = propuestas.filter((p) => p.que === g);
          return suyas.length ? (
            <section key={g} aria-label={t(`semana.${g}`)}>
              <h3 className="pb-1 text-sm font-semibold text-tenue">{t(`semana.${g}`)}</h3>
              <div className="-mx-3 grid gap-0.5">
                {suyas.map((p) => (
                  <Renglon key={p.id} p={p} {...de(p)} secciones={secciones} alElegir={() => cambiar(p, { si: !de(p).si })} alMover={(seccion) => cambiar(p, { seccion })} />
                ))}
              </div>
            </section>
          ) : null;
        })}
        <div className="flex items-center gap-2 border-t border-linea pt-4 text-sm text-tenue">
          <span className="flex-1 truncate" title={carpeta}>{t("semana.busca_en", carpeta)}</span>
          {propia && <Button variant="ghost" size="sm" onClick={() => haz({ tipo: "semanaEnDescargas" })}>{t("semana.volver_descargas")}</Button>}
          <Button variant="ghost" size="sm" onClick={() => haz({ tipo: "elegirCarpetaSemana" })}><FolderOpen strokeWidth={1.75} />{t("semana.otra_carpeta")}</Button>
        </div>
      </Cuerpo>
      <Botones>
        <Button variant="outline" onClick={cerrar}>{t("cancelar")}</Button>
        <Button disabled={!elegidas.length} onClick={() => haz({ tipo: "agregarSemana", elegidas: elegidas.map((p) => ({ id: p.id, seccion: de(p).seccion })) })}>
          {elegidas.length ? t("semana.agregar", elegidas.length) : t("semana.agregar_nada")}
        </Button>
      </Botones>
    </Dialogo>
  );
}
