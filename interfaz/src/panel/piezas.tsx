import { cn } from "cn";
import {
  AlarmClock, BookOpen, Church, CircleDashed, Clapperboard, FileText, Image, type LucideIcon, Megaphone, MonitorUp, Music, Music2, Volume2,
} from "lucide-react";
import type { ComponentProps, ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { Pista } from "@/components/ui/tooltip";
import { reloj } from "@/cuadro";
import type { Cosa, TipoCosa } from "@/nucleo";
import { idioma, t } from "@/textos";
import { UNA_VEZ } from "./clics";

const ICONOS: Record<TipoCosa, LucideIcon> = {
  biblia: BookOpen, himno: Music, cancion: Music2, aviso: Megaphone, video: Clapperboard, audio: Volume2,
  imagen: Image, pdf: FileText, cuenta: AlarmClock, portada: Church, momento: CircleDashed,
};

export function Icono({ clase, className }: { clase: TipoCosa; className?: string }) {
  const I = ICONOS[clase];
  return <I className={cn("size-4 shrink-0 text-gris", className)} strokeWidth={1.75} aria-hidden />;
}

export const nombre = (c: Cosa) =>
  c.titulo || t(c.clase === "cuenta" ? "programa.cuenta" : c.clase === "portada" ? "portada" : c.clase === "himno" ? "himno.sin_nombre" : "programa.aviso");

/** El nombre como se lo busca: un himno, con su número adelante. */
export function Titulo({ cosa }: { cosa: Cosa }) {
  return (
    <>
      {cosa.numero !== null && <span className="mr-2 font-mono text-[0.85em] font-normal text-tenue">{cosa.numero}</span>}
      {nombre(cosa)}
    </>
  );
}

/** «Ana · 5 min»: lo que se sabe de un momento. */
export const deQuien = (c: Cosa) => (c.clase === "momento" ? [c.detalle, duracion(c)].filter(Boolean).join(" · ") : "");

export const hora = (minutos: number) => `${Math.floor(minutos / 60)}:${String(minutos % 60).padStart(2, "0")}`;

/** Lo que dura, o a qué hora termina. */
export function duracion(c: Cosa) {
  if (c.segundos) return reloj(c.segundos);
  if (c.minutos) return t("cuenta.minutos", c.minutos);
  return c.hora !== null ? hora(c.hora) : "";
}

/** Una palabra con su color: nunca el color solo. */
export function Senal({ tipo, children }: { tipo: "vivo" | "listo" | "nada"; children?: ReactNode }) {
  const color = { vivo: "text-vivo-letra", listo: "text-listo", nada: "text-tenue" }[tipo];
  return (
    <span className={cn("inline-flex shrink-0 items-center gap-2 text-sm font-semibold", color)}>
      <i className={cn("size-2 rounded-full", { vivo: "bg-vivo", listo: "bg-listo", nada: "border border-gris" }[tipo])} />
      {children ?? t({ vivo: "monitor.en_vivo", listo: "estado.listo", nada: "estado.nada_listo" }[tipo])}
    </span>
  );
}

export function Monitor({ className, children, ...p }: ComponentProps<"div">) {
  return <div {...p} data-monitor className={cn("relative aspect-video overflow-hidden rounded-lg border border-linea bg-black", className)}>{children}</div>;
}

/** «2026-12-26» como lo diría una persona, también el segundo de ese día,
 *  «2026-12-26 (2)». Otro nombre queda igual. */
export function fecha(f: string) {
  const m = /^(\d{4})-(\d{2})-(\d{2})( \(\d+\))?$/.exec(f);
  if (!m) return f;
  const otro = +m[1]! !== new Date().getFullYear();
  return new Intl.DateTimeFormat(idioma, { weekday: "long", day: "numeric", month: "long", ...(otro && { year: "numeric" }) }).format(new Date(+m[1]!, +m[2]! - 1, +m[3]!)) + (m[4] ?? "");
}

export function hoy(corto = false) {
  const f = new Intl.DateTimeFormat(idioma, { weekday: "long", day: "numeric", month: corto ? "short" : "long" }).format(new Date()).replace(",", "");
  return f.charAt(0).toUpperCase() + f.slice(1);
}

/** Vuelve a escribir en el buscador. */
export const alBuscador = () => document.querySelector<HTMLInputElement>("[data-buscador]")?.focus({ preventScroll: true });

/** Un botón con solo un dibujo: su nombre y su tecla salen al quedarse encima. */
export function BotonDibujo({ icono: I, nombre, tecla, lado, ...p }: {
  icono: LucideIcon; nombre: string; tecla?: string; lado?: ComponentProps<typeof Pista>["lado"];
} & ComponentProps<typeof Button>) {
  return (
    <Pista texto={nombre} tecla={tecla} lado={lado}>
      <Button variant="ghost" size="icon-sm" aria-label={nombre} {...p}><I strokeWidth={1.75} /></Button>
    </Pista>
  );
}

/** Sale ya, con un solo clic. Va al final de cada renglón que se puede mandar. */
export function Proyectar({ alTocar, siempre, deQue }: { alTocar: () => void; siempre?: boolean; deQue?: string }) {
  return (
    <Button
      {...UNA_VEZ} variant="outline" size="sm" tabIndex={-1} aria-label={deQue ? t("proyectar.esto", deQue) : undefined}
      onClick={(ev) => { ev.stopPropagation(); alTocar(); }}
      className={cn("h-7 shrink-0 text-blanco", !siempre && "hidden group-hover/uno:inline-flex")}
    >
      <MonitorUp strokeWidth={1.75} />{t("proyectar")}
    </Button>
  );
}
