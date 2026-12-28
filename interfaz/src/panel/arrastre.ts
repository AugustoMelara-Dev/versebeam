// Arrastrar filas del programa. Va con el puntero y no con el arrastre del
// navegador: en Windows, la ventana se queda con ese para los archivos.
import { useEffect, useRef, useState } from "react";
import { haz } from "@/nucleo";

export interface Destino { seccion: number; antesDe: number | null }
export interface Arrastre extends Destino { id: number; x: number; y: number; titulo: string }

/** Cuánto hay que mover el mouse para que un clic pase a ser un arrastre. */
const MINIMO = 6;

export function usarArrastre(caja: React.RefObject<HTMLElement | null>) {
  const [arrastre, poner] = useState<Arrastre | null>(null);
  const toca = useRef<{ id: number; x: number; y: number; titulo: string } | null>(null);
  const actual = useRef<Arrastre | null>(null);
  const cambiar = (a: Arrastre | null) => poner((actual.current = a));

  useEffect(() => {
    const c = caja.current!;
    const dondeCae = (y: number): Destino | null => {
      let destino: Destino | null = null;
      for (const s of c.querySelectorAll<HTMLElement>("[data-seccion]")) {
        if (y < s.getBoundingClientRect().top && destino) break;
        destino = { seccion: Number(s.dataset.seccion), antesDe: null };
        for (const f of s.querySelectorAll<HTMLElement>("[data-fila]")) {
          const r = f.getBoundingClientRect();
          if (y < r.top + r.height / 2) return { ...destino, antesDe: Number(f.dataset.fila) };
        }
      }
      return destino;
    };
    const baja = (ev: PointerEvent) => {
      const f = (ev.target as HTMLElement).closest<HTMLElement>("[data-fila]");
      if (f && ev.button === 0 && !(ev.target as HTMLElement).closest("button"))
        toca.current = { id: Number(f.dataset.fila), x: ev.clientX, y: ev.clientY, titulo: f.dataset.titulo ?? "" };
    };
    const mueve = (ev: PointerEvent) => {
      const d = toca.current;
      if (!d || (!actual.current && Math.hypot(ev.clientX - d.x, ev.clientY - d.y) < MINIMO)) return;
      const r = c.getBoundingClientRect();
      if (ev.clientY < r.top + 28) c.scrollBy({ top: -10 });
      if (ev.clientY > r.bottom - 28) c.scrollBy({ top: 10 });
      const destino = dondeCae(ev.clientY);
      if (destino) cambiar({ id: d.id, titulo: d.titulo, x: ev.clientX, y: ev.clientY, ...destino });
    };
    const suelta = () => {
      const a = actual.current;
      toca.current = null;
      if (!a) return;
      if (a.antesDe !== a.id) haz({ tipo: "mover", id: a.id, seccion: a.seccion, antesDe: a.antesDe });
      cambiar(null);
      // El clic que sigue a soltar no deja lista la fila.
      const callar = (ev: Event) => { ev.stopPropagation(); ev.preventDefault(); };
      addEventListener("click", callar, { capture: true, once: true });
      setTimeout(() => removeEventListener("click", callar, { capture: true }), 0);
    };
    const olvida = () => { toca.current = null; cambiar(null); };
    const tecla = (ev: KeyboardEvent) => {
      if (ev.key !== "Escape" || !actual.current) return;
      ev.preventDefault();
      ev.stopPropagation();
      olvida();
    };
    c.addEventListener("pointerdown", baja);
    addEventListener("pointermove", mueve);
    addEventListener("pointerup", suelta);
    addEventListener("pointercancel", olvida);
    addEventListener("blur", olvida);
    addEventListener("keydown", tecla, { capture: true });
    return () => {
      c.removeEventListener("pointerdown", baja);
      removeEventListener("pointermove", mueve);
      removeEventListener("pointerup", suelta);
      removeEventListener("pointercancel", olvida);
      removeEventListener("blur", olvida);
      removeEventListener("keydown", tecla, { capture: true });
    };
  }, []);
  return arrastre;
}
