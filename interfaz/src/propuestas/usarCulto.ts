import { useEffect, useReducer, useRef } from "react";
import { type Accion, type Estado, inicial, type Momento, reducir, todas } from "./culto";
import { PORTADA } from "./datos";

export interface Culto {
  e: Estado;
  haz: (x: Accion) => void;
  campo: React.RefObject<HTMLInputElement | null>;
}

/** El teclado del culto: lo que se escribe va siempre al buscador. */
export function usarCulto(momento: Momento): Culto {
  const [e, haz] = useReducer(reducir, momento, inicial);
  const campo = useRef<HTMLInputElement>(null);
  const actual = useRef(e);
  useEffect(() => {
    actual.current = e;
  });

  useEffect(() => {
    campo.current?.focus({ preventScroll: true });
    const reloj = setInterval(() => {
      const { video, musica } = actual.current;
      if (video.corre || musica?.corre) haz({ a: "tic", s: 0.25 });
    }, 250);
    // Un clic no se lleva el foco: Enter sigue siendo «Mandar».
    const clic = (ev: MouseEvent) => {
      const t = ev.target as HTMLElement;
      if (!t.closest("input,[role=slider],[draggable=true]")) ev.preventDefault();
    };
    // Un Enter repetido por nervios no manda lo que recién quedó listo.
    let elegido = -Infinity;
    const tecla = (ev: KeyboardEvent) => {
      // Un cuadro abierto ya usó la tecla (Esc lo cierra y nada más).
      if (ev.defaultPrevented || ev.altKey || ev.metaKey) return;
      const foco = document.activeElement;
      const enBuscador = foco === campo.current || foco === document.body || foco === null;
      const enBoton = !enBuscador && foco.matches("button");
      const hay = actual.current;
      const eligiendo = hay.consulta !== "" && !hay.exacta && hay.hallados.length > 0;
      const accion = ((): Accion | null => {
        switch (ev.key) {
          case "Enter": {
            if (enBoton || ev.repeat || ev.timeStamp - elegido < 500) return null;
            const fila = foco?.closest<HTMLElement>("[data-fila]")?.dataset.fila;
            const cosa = todas(hay.programa).find((c) => c.id === fila);
            if (eligiendo || cosa) elegido = ev.timeStamp;
            if (!cosa) return { a: "enter" };
            campo.current?.focus({ preventScroll: true });
            return { a: "preparar", cosa };
          }
          case "Escape": return ev.repeat ? null : { a: "escape" };
          case "F8": return { a: ev.shiftKey ? "volver" : "apagar" };
          case "F6": return { a: "preparar", cosa: PORTADA };
          case "ArrowDown":
          case "ArrowUp": {
            if (foco?.matches("[role=slider]")) return null;
            const paso = ev.key === "ArrowDown" ? 1 : -1;
            if (ev.shiftKey) return { a: "empezar", paso };
            return ev.ctrlKey ? { a: "delPrograma", paso } : eligiendo ? { a: "marcar", paso } : { a: "paso", paso };
          }
          case " ": return ev.ctrlKey ? { a: "pausa" } : null;
          // Con algo escrito, Ctrl Z corrige lo escrito.
          case "z": return ev.ctrlKey && hay.consulta === "" ? { a: "deshacer" } : null;
          case "l": {
            const c = eligiendo ? hay.hallados[hay.marcado] : hay.listo?.cosa;
            return ev.ctrlKey && c ? { a: "agregar", cosa: c } : null;
          }
          default: return null;
        }
      })();
      if (accion) {
        ev.preventDefault();
        haz(accion);
      } else if (!enBuscador && ev.key.length === 1 && ev.key !== " " && !ev.ctrlKey) {
        campo.current?.focus({ preventScroll: true });
      }
    };
    document.addEventListener("mousedown", clic);
    document.addEventListener("keydown", tecla);
    return () => {
      clearInterval(reloj);
      document.removeEventListener("mousedown", clic);
      document.removeEventListener("keydown", tecla);
    };
  }, []);
  return { e, haz, campo };
}
