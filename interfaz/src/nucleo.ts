// El puente con Rust. La lógica está allá: estas páginas dibujan lo que llega
// y avisan lo que hizo el operador. Los tipos son los de
// `crates/versebeam-app/src/puente.rs`.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

export interface Renglon {
  texto: string;
  /** Lugar y tamaño, en partes del ancho de la pantalla. */
  x: number;
  y: number;
  tam: number;
  alto: number;
  familia: string;
  peso: number;
}

export type Cuadro =
  | { tipo: "negro" }
  | { tipo: "portada"; nombre: string; ciudad: string }
  | { tipo: "texto"; proporcion: number; renglones: Renglon[]; lamina: string | null; fondo: string };

export interface Vista {
  consulta: string;
  presentando: boolean;
  hayProyector: boolean;
  negro: boolean;
  capitulo: string;
  biblia: string;
  versiculos: string[];
  elegidos: [number, number] | null;
  listo: [string, Cuadro] | null;
  vivo: Cuadro;
  citaViva: string | null;
  versiculoVivo: number | null;
  hallados: { cita: string; texto: string }[];
  marcado: number;
  aviso: string | null;
  pregunta: boolean;
}

export type Accion =
  | { tipo: "escribir"; texto: string }
  | { tipo: "enter" | "siguiente" | "anterior" | "escape" | "negro" | "presentar" | "confirmar" | "cancelar" }
  | { tipo: "marcar"; paso: number }
  | { tipo: "elegirOpcion"; cual: number }
  | { tipo: "clic"; versiculo: number; extender: boolean };

export const pedirVista = () => invoke<Vista>("vista");
export const pedirCuadro = () => invoke<Cuadro>("cuadro");
export const hacer = (que: Accion) => invoke<Vista>("accion", { que });
export const alCambiarCuadro = (f: (c: Cuadro) => void) =>
  getCurrentWebviewWindow().listen<Cuadro>("cuadro", (e) => f(e.payload));
