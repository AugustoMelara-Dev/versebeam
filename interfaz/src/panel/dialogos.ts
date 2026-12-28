// Qué cuadro está abierto. Mientras hay uno, Enter y las flechas son suyas:
// Rust lo sabe y no manda nada; F8 apaga igual. Rust también dice cuándo lo
// escrito quedó guardado, y recién ahí se cierra: un error no borra nada.
import { useSyncExternalStore } from "react";
import { alCambiar, type Fila, haz, leer } from "@/nucleo";

export interface Letra { titulo: string; autor: string; letra: string; pie: boolean }

export type Dialogo =
  | { que: "teclas" }
  | { que: "cancion"; antes: Letra | null }
  | { que: "aviso" | "cuenta"; seccion: number; fila?: Fila }
  | { que: "citas"; seccion: number | null }
  | { que: "seccion"; seccion: number | null }
  | { que: "guardar" }
  | { que: "abrir" }
  | { que: "semana" | "celular" | "plataforma" };

let actual: Dialogo | null = null;
let abierto = false;
const oyentes = new Set<() => void>();
const poner = (d: Dialogo | null) => {
  actual = d;
  abierto = false;
  oyentes.forEach((f) => f());
};

export function abrir(d: Dialogo) {
  haz({ tipo: "formulario", abierto: true });
  poner(d);
}
export function cerrar() {
  haz({ tipo: "formulario", abierto: false });
  poner(null);
}

alCambiar("estado", () => {
  const { formulario } = leer("estado");
  if (actual && abierto && !formulario) poner(null);
  abierto = formulario;
});

export const usarDialogo = () => useSyncExternalStore((f) => (oyentes.add(f), () => void oyentes.delete(f)), () => actual);

/** Hay algo abierto encima del panel. */
export const tapado = () => actual !== null || leer("ajustes").abiertos || leer("guia") !== null || leer("estado").pregunta !== null;
