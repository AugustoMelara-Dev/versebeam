// Lo que comparten las páginas del medio: el encabezado, los versículos o
// estrofas, y las listas largas. Un clic deja listo; dos clics, o el botón
// «Proyectar», lo mandan.
import { cn } from "cn";
import { memo, type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import { type Cosa, type Punto, usar } from "@/nucleo";
import { t } from "@/textos";
import { ELIGE, mandar } from "./clics";
import { Proyectar } from "./piezas";

/** Un anuncio o una cuenta corregidos se llaman igual que los que ve la iglesia, y son otros. */
export const misma = (a: Cosa, b: Cosa) => a.clase === b.clase
  && (a.numero !== null ? a.numero === b.numero : a.titulo === b.titulo && a.detalle === b.detalle && a.minutos === b.minutos && a.hora === b.hora);

export function Encabezado({ titulo, detalle, children }: { titulo: ReactNode; detalle?: ReactNode; children?: ReactNode }) {
  return (
    <header className="flex min-h-[70px] shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-8 pt-4 pb-2">
      <h1 className={cn("max-w-full truncate font-serif text-[27px] leading-tight text-blanco", !detalle && "grow")}>{titulo}</h1>
      {detalle && <span className="min-w-0 flex-1 basis-auto truncate text-sm text-tenue">{detalle}</span>}
      {children && <div className="flex max-w-full flex-wrap items-center gap-x-3 gap-y-2">{children}</div>}
    </header>
  );
}

/** Un versículo o una estrofa: qué es y si está en vivo o listo. */
const Renglon = memo(function Renglon({ rotulo, texto, como, ancho, i, alTocar }: {
  rotulo: string; texto: string; como: "" | "vivo" | "negro" | "listo"; ancho: string; i: number; alTocar: (i: number, extender: boolean) => void;
}) {
  const marca = como === "vivo" || como === "listo";
  const letra = { vivo: "font-semibold text-vivo-letra", listo: "font-semibold text-listo", negro: "text-tenue", "": "text-tenue" }[como];
  return (
    <div data-i={i} {...ELIGE} onClick={(ev) => alTocar(i, ev.shiftKey)} className={cn("group/uno relative flex gap-4 rounded-lg px-3 py-[7px] hover:bg-caja2", marca && "bg-caja2")}>
      {marca && <i className={cn("absolute inset-y-2 left-0 w-[3px] rounded-full", como === "vivo" ? "bg-vivo" : "bg-listo")} />}
      <span className={cn("shrink-0 pt-[3px] text-[13px] tabular-nums", ancho, letra)}>{rotulo}</span>
      <span className={cn("flex-1 font-serif text-[17.5px] leading-[1.45] whitespace-pre-line min-[1600px]:text-[21px]", marca ? "text-blanco" : "text-tinta")}>{texto}</span>
      {como && <span className={cn("shrink-0 pt-[3px] text-[13px]", letra)}>{t({ vivo: "monitor.en_vivo", listo: "estado.listo", negro: "estado.en_negro" }[como])}</span>}
      {como !== "vivo" && (
        <span className="absolute top-1.5 right-2 rounded-lg bg-caja2">
          <Proyectar alTocar={() => { alTocar(i, false); mandar(); }} />
        </span>
      )}
    </div>
  );
});

/** Las estrofas sin nombre se cuentan: «2» es la segunda. */
export function contadas(estrofas: [string, string][]): [string, string][] {
  let n = 0;
  return estrofas.map(([rotulo, texto]) => [rotulo || String(++n), texto]);
}

/** Los renglones de una página. Se corre sola para mostrar el que importa. */
export function Renglones({ clave, renglones, ancho, tramo, alTocar }: {
  clave: string;
  renglones: [string, string][];
  ancho: string;
  /** De qué a qué renglón va ese punto, si es de esta página. */
  tramo: (p: Punto | null) => [number, number] | null;
  alTocar: (i: number, extender: boolean) => void;
}) {
  const e = usar("estado");
  const caja = useRef<HTMLDivElement>(null);
  const vivo = tramo(e.vivo);
  const listo = tramo(e.listo);
  const mira = listo?.[0] ?? vivo?.[0] ?? 0;
  // Lo que se acaba de tocar ya se ve: la página no se mueve debajo del mouse.
  const tocado = useRef(false);
  const tocar = useCallback((i: number, extender: boolean) => { tocado.current = true; alTocar(i, extender); }, [alTocar]);
  useEffect(() => {
    caja.current?.querySelector(`[data-i="${mira}"]`)?.scrollIntoView({ block: mira > 1 && !tocado.current ? "center" : "nearest" });
    tocado.current = false;
  }, [clave, mira]);
  const en = (x: [number, number] | null, i: number) => !!x && i >= x[0] && i <= x[1];
  return (
    <div ref={caja} className="flex-1 overflow-y-auto px-5 pb-6">
      {renglones.map(([rotulo, texto], i) =>
        texto ? (
          <Renglon key={i} i={i} rotulo={rotulo} texto={texto} ancho={ancho} alTocar={tocar}
            como={en(vivo, i) && !e.negro ? "vivo" : en(listo, i) ? "listo" : en(vivo, i) ? "negro" : ""} />
        ) : null,
      )}
    </div>
  );
}

const ALTO = 40;
/** Al correr la lista solo se dibujan los que entran: los demás no cambiaron. */
const Puesto = memo(function Puesto<T>({ x, i, dibujar }: { x: T; i: number; dibujar: (x: T) => ReactNode }) {
  return <div className="absolute inset-x-0" style={{ top: i * ALTO, height: ALTO }}>{dibujar(x)}</div>;
}) as <T>(p: { x: T; i: number; dibujar: (x: T) => ReactNode }) => ReactNode;

/** Miles de renglones: se dibujan solo los que se ven. */
export function Lista<T>({ de, children }: { de: T[]; children: (x: T) => ReactNode }) {
  const caja = useRef<HTMLDivElement>(null);
  const [[desde, hasta], ver] = useState([0, 40]);
  const mirar = () => {
    const c = caja.current;
    // El aviso de tamaño puede llegar cuando la lista ya se fue.
    if (!c) return;
    const primero = Math.max(0, Math.floor(c.scrollTop / ALTO) - 8);
    ver((v) => {
      const ultimo = primero + Math.ceil(c.clientHeight / ALTO) + 16;
      return v[0] === primero && v[1] === ultimo ? v : [primero, ultimo];
    });
  };
  useEffect(() => {
    const o = new ResizeObserver(mirar);
    o.observe(caja.current!);
    return () => o.disconnect();
  }, []);
  return (
    <div ref={caja} onScroll={mirar} className="flex-1 overflow-y-auto px-5 pb-6">
      <div className="relative" style={{ height: de.length * ALTO }}>
        {de.slice(desde, hasta).map((x, i) => (
          <Puesto key={desde + i} x={x} i={desde + i} dibujar={children} />
        ))}
      </div>
    </div>
  );
}

export const FILA = "group/uno flex h-full items-center gap-4 rounded-lg px-3 hover:bg-caja2";

