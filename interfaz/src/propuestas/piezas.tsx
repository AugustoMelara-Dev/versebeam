import {
  AlarmClock, BookOpen, Church, Clapperboard, Image, type LucideIcon, Megaphone, Music, Pause, Play, Search,
  Volume2, X,
} from "lucide-react";
import type { DragEvent, KeyboardEvent, ReactNode } from "react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { Slider } from "@/components/ui/slider";
import { aMedias, enTiempo, lugar, nombre, reloj, todas } from "./culto";
import { type Cosa, SEMANA, type Tipo } from "./datos";
import type { Culto } from "./usarCulto";

export const ICONOS: Record<Tipo, LucideIcon> = {
  biblia: BookOpen, himno: Music, anuncio: Megaphone, video: Clapperboard,
  musica: Volume2, imagen: Image, cuenta: AlarmClock, portada: Church,
};

export function Icono({ cosa, className }: { cosa: Cosa; className?: string }) {
  const I = ICONOS[cosa.tipo];
  return <I className={cn("size-4 shrink-0 text-gris", className)} strokeWidth={1.75} aria-hidden />;
}

/** El nombre como se lo busca: un himno, con su número adelante. */
export function Titulo({ cosa }: { cosa: Cosa }) {
  return (
    <>
      {cosa.numero && <span className="mr-2 font-mono text-[0.85em] font-normal text-tenue">{cosa.numero}</span>}
      {nombre(cosa)}
    </>
  );
}

/** Enter, dibujado dentro del botón blanco; apagado, se apaga con él. */
export const TeclaMandar = ({ si, className }: { si: boolean; className?: string }) => (
  <Kbd className={cn(si ? "border-negro/30 bg-transparent text-negro" : "border-linea bg-transparent text-gris", className)}>Enter</Kbd>
);

/** Una palabra con su color: nunca el color solo. */
export function Senal({ tipo, children }: { tipo: "vivo" | "listo" | "nada"; children?: ReactNode }) {
  const color = { vivo: "text-vivo", listo: "text-listo", nada: "text-tenue" }[tipo];
  return (
    <span className={cn("inline-flex shrink-0 items-center gap-2 text-sm font-semibold", color)}>
      <i className={cn("size-2 rounded-full", { vivo: "bg-vivo", listo: "bg-listo", nada: "border border-gris" }[tipo])} />
      {children ?? { vivo: "En vivo", listo: "Listo", nada: "Nada listo" }[tipo]}
    </span>
  );
}

/** `avisa`: los avisos del programa salen acá, en el lado libre del campo. */
export function Buscador({ c, className, grande, avisa }: { c: Culto; className?: string; grande?: boolean; avisa?: boolean }) {
  return (
    <label
      className={cn(
        "flex items-center gap-3 rounded-xl border border-linea2 bg-negro px-3.5 transition-colors focus-within:border-celeste",
        grande ? "h-[52px]" : "h-[42px]", className,
      )}
    >
      <Search className="size-[18px] shrink-0 text-tenue" strokeWidth={1.75} aria-hidden />
      <input
        ref={c.campo}
        value={c.e.consulta}
        onChange={(ev) => c.haz({ a: "escribir", texto: ev.target.value })}
        placeholder="jn316, h331, no se turbe, misionero"
        aria-label="Buscar en la Biblia, himnos, videos y programa"
        spellCheck={false}
        autoComplete="off"
        className={cn("h-full flex-1 bg-transparent font-mono text-blanco outline-none placeholder:text-gris", grande ? "text-[17px]" : "text-[15px]")}
      />
      {avisa && !c.e.consulta && <Aviso c={c} className="shrink-0" />}
      {c.e.consulta && (
        <span className="flex items-center gap-2 text-sm text-tenue">
          <Kbd>Esc</Kbd> borra
        </span>
      )}
    </label>
  );
}

const CLASES: [string, Tipo[]][] = [
  ["Himnos", ["himno"]],
  ["Videos y programa", ["video", "musica", "imagen", "cuenta", "portada", "anuncio"]],
  ["Biblia", ["biblia"]],
];

function Marcado({ texto, q }: { texto: string; q: string }) {
  const llano = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  const palabras = llano(q).split(/\s+/).filter((p) => p.length > 1);
  return texto.split(/(\s+)/).map((p, i) =>
    palabras.some((x) => llano(p).includes(x)) ? <b key={i} className="font-semibold text-blanco">{p}</b> : p,
  );
}

/** Lo encontrado, agrupado. Las flechas eligen y Enter lo deja listo. */
export function Resultados({ c, className }: { c: Culto; className?: string }) {
  const { hallados, consulta, marcado } = c.e;
  if (!hallados.length && aMedias(consulta))
    return (
      <div className={cn("p-6 text-tenue", className)}>
        <p className="text-blanco">Seguí escribiendo.</p>
        <p className="mt-1">Una cita va así: jn316. Un himno, así: h331.</p>
      </div>
    );
  if (!hallados.length)
    return (
      <div className={cn("p-6 text-tenue", className)}>
        <p className="text-blanco">No hay nada con «{consulta}».</p>
        <p className="mt-1">Probá con una cita, el número de un himno o palabras del texto.</p>
      </div>
    );
  return (
    <div className={cn("overflow-y-auto p-2", className)} role="listbox" aria-label="Encontrados">
      {CLASES.map(([titulo, tipos]) => {
        const suyos = hallados.filter((h) => tipos.includes(h.tipo));
        return suyos.length ? (
          <div key={titulo} className="mb-2">
            <div className="px-3 pt-2 pb-1 text-[13px] text-tenue">{titulo}</div>
            {suyos.map((h) => {
              const k = hallados.indexOf(h);
              const texto = h.tramo ? h.pantallas[h.tramo[0]]!.texto : h.tipo === "himno" ? h.pantallas[0]!.texto.replace(/\n/g, " ") : h.detalle;
              return (
                <div
                  key={h.id}
                  role="option"
                  aria-selected={k === marcado}
                  onClick={() => c.haz({ a: "preparar", cosa: h })}
                  className={cn(
                    "flex h-11 items-center gap-3 rounded-lg border border-transparent px-3 hover:bg-caja2",
                    k === marcado && "border-celeste/60 bg-caja2",
                  )}
                >
                  <Icono cosa={h} className={k === marcado ? "text-celeste" : ""} />
                  <span className="shrink-0 font-semibold text-blanco">
                    <Titulo cosa={h} />
                  </span>
                  <span className={cn("flex-1 truncate text-tenue", h.tramo && "font-serif")}>
                    <Marcado texto={texto} q={consulta} />
                  </span>
                  {k === marcado && <span className="flex shrink-0 items-center gap-2 text-sm text-tenue"><Kbd>Enter</Kbd> lo deja listo</span>}
                </div>
              );
            })}
          </div>
        ) : null;
      })}
    </div>
  );
}

/** El avance de lo que está en vivo. Siempre ocupa lo mismo: nada se corre. */
export function Avance({ c, className }: { c: Culto; className?: string }) {
  const { vivo, video, negro, volumen } = c.e;
  const caja = cn("flex h-9 items-center gap-3 text-sm text-tenue", className);
  if (!vivo) return <div className={caja}>El proyector está en negro.</div>;
  if (!enTiempo(vivo.cosa))
    return (
      <div className={caja}>
        <span className="truncate">{negro ? "En negro. Shift F8 lo muestra otra vez." : lugar(vivo)}</span>
      </div>
    );
  const total = vivo.cosa.segundos ?? 0;
  const volver = () => c.campo.current?.focus({ preventScroll: true });
  return (
    <div className={caja}>
      <Button variant="ghost" size="icon-sm" className="-ml-1.5 text-blanco" disabled={negro} onClick={() => c.haz({ a: "pausa" })} aria-label={video.corre ? "Pausar" : video.t >= total ? "Ver de nuevo" : "Seguir"} title="Ctrl Espacio">
        {video.corre ? <Pause /> : <Play />}
      </Button>
      <Slider value={[video.t]} max={total} step={1} onValueChange={([t]) => c.haz({ a: "ir", t: t ?? 0 })} onPointerUp={volver} aria-label="Punto del video" className="flex-1" />
      <span className="w-[84px] text-right tabular-nums text-tinta">faltan {reloj(total - video.t)}</span>
      <Volume2 className="ml-1 size-4 shrink-0" strokeWidth={1.75} aria-hidden />
      <Slider value={[volumen]} onValueChange={([v]) => c.haz({ a: "volumen", v: v ?? 0 })} onPointerUp={volver} aria-label="Volumen" className="w-16" />
    </div>
  );
}

/** La música suena aparte: no toca la pantalla. */
export function Suena({ c }: { c: Culto }) {
  const m = c.e.musica;
  if (!m) return null;
  return (
    <span className="flex items-center gap-1 text-sm whitespace-nowrap text-tenue">
      <Button variant="ghost" size="icon-sm" onClick={() => c.haz({ a: "pausaMusica" })} aria-label={m.corre ? "Pausar la música" : "Seguir la música"}>
        {m.corre ? <Pause /> : <Play />}
      </Button>
      {m.cosa.titulo} <span className="ml-1 tabular-nums">{reloj((m.cosa.segundos ?? 0) - m.t)}</span>
    </span>
  );
}

export function Semana({ c, children }: { c: Culto; children: ReactNode }) {
  const ya = todas(c.e.programa).map((x) => x.id);
  return (
    <Popover>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent align="start" onCloseAutoFocus={(ev) => { ev.preventDefault(); c.campo.current?.focus({ preventScroll: true }); }} className="w-[340px] gap-0 rounded-xl border border-linea2 bg-caja2 p-2 shadow-none ring-0">
        <p className="px-2 pt-1 pb-2 text-sm text-tenue">Está en la carpeta de descargas. Elegí qué sumar.</p>
        {SEMANA.map((s) => (
          <div key={s.id} className="flex h-11 items-center gap-3 rounded-lg px-2">
            <Icono cosa={s} />
            <span className="flex-1 truncate text-blanco">{s.titulo}</span>
            <span className="text-sm tabular-nums text-tenue">{reloj(s.segundos ?? 0)}</span>
            {ya.includes(s.id) ? (
              <span className="w-[76px] text-right text-sm text-tenue">Agregado</span>
            ) : (
              <Button variant="outline" size="sm" className="w-[76px]" onClick={() => c.haz({ a: "agregar", cosa: s })}>Agregar</Button>
            )}
          </div>
        ))}
      </PopoverContent>
    </Popover>
  );
}

export function Fondos({ c }: { c: Culto }) {
  return (
    <div className="flex items-center gap-0.5" role="group" aria-label="Fondo de lo próximo que se mande">
      <span className="mr-1.5 text-sm text-tenue">Fondo</span>
      {(["lamina", "oscuro", "claro"] as const).map((f) => (
        <Button key={f} variant="ghost" size="sm" aria-pressed={c.e.fondo === f} onClick={() => c.haz({ a: "fondo", fondo: f })}
          className="aria-pressed:bg-caja3 aria-pressed:text-blanco">
          {{ lamina: "Grabado", oscuro: "Oscuro", claro: "Claro" }[f]}
        </Button>
      ))}
    </div>
  );
}

/** El aviso ocupa un lugar fijo y no tapa nada. */
export function Aviso({ c, className }: { c: Culto; className?: string }) {
  if (!c.e.aviso) return null;
  return (
    <div role="status" className={cn("flex items-center gap-3 text-sm text-tinta", className)}>
      <span className="truncate">{c.e.aviso.texto}</span>
      {c.e.aviso.deshace && <Button variant="outline" size="sm" className="h-7" onClick={() => c.haz({ a: "deshacer" })}>Deshacer</Button>}
    </div>
  );
}

/** Qué dice una cosa, o una pantalla suya, de sí misma. */
export function estadoDe({ vivo, negro, listo }: Culto["e"], id: string, i?: number) {
  const es = (p: typeof vivo) => p?.cosa.id === id && (i === undefined || p.i === i);
  if (es(vivo) && !negro) return { vivo: true, listo: false, palabra: "En vivo", letra: "font-semibold text-vivo" };
  if (es(listo)) return { vivo: false, listo: true, palabra: "Listo", letra: "font-semibold text-listo" };
  return { vivo: false, listo: false, palabra: es(vivo) ? "En negro" : "", letra: "text-tenue" };
}

/** Lo que toda fila del programa sabe hacer, con mouse y con teclado. */
export function propsDeFila(c: Culto, cosa: Cosa, seccion: number) {
  return {
    "data-fila": cosa.id,
    draggable: true,
    tabIndex: 0,
    onDragStart: (ev: DragEvent) => ev.dataTransfer.setData("text/plain", cosa.id),
    onDragOver: (ev: DragEvent) => ev.preventDefault(),
    onDrop: (ev: DragEvent) => {
      ev.preventDefault();
      ev.stopPropagation();
      c.haz({ a: "mover", id: ev.dataTransfer.getData("text/plain"), antesDe: cosa.id, seccion });
    },
    onClick: () => {
      c.haz({ a: "preparar", cosa });
      c.campo.current?.focus({ preventScroll: true });
    },
    onKeyDown: (ev: KeyboardEvent) => {
      const paso = { ArrowUp: -1, ArrowDown: 1 }[ev.key] as 1 | -1 | undefined;
      if (ev.key === "Delete") {
        c.haz({ a: "quitar", id: cosa.id });
        c.campo.current?.focus({ preventScroll: true });
      } else if (ev.altKey && paso) {
        c.haz({ a: "correr", id: cosa.id, paso });
        requestAnimationFrame(() => document.querySelector<HTMLElement>(`[data-fila="${cosa.id}"]`)?.focus());
      } else return;
      ev.preventDefault();
    },
  };
}

/** La tecla para empezar en otra estrofa o versículo. */
export const OtraPantalla = ({ c }: { c: Culto }) =>
  (c.e.listo?.cosa.pantallas.length ?? 0) > 1 ? (
    <span className="flex items-center gap-1.5 text-sm text-tenue"><Kbd>Shift ↓</Kbd> otra</span>
  ) : null;

export function Quitar({ c, cosa }: { c: Culto; cosa: Cosa }) {
  return (
    <Button
      variant="ghost" size="icon-sm" aria-label={`Quitar ${nombre(cosa)} del programa`}
      tabIndex={-1} title="Supr"
      className="hidden size-6 group-hover/fila:inline-flex group-focus/fila:inline-flex"
      onClick={(ev) => { ev.stopPropagation(); c.haz({ a: "quitar", id: cosa.id }); }}
    >
      <X />
    </Button>
  );
}

export { Kbd };
