// Cómo llega cada página a Rust. En el programa, por Tauri. En `--mode
// navegador`, por el servidor de `examples/navegador.rs`: el mismo Rust, para
// usarlo y sacarle capturas en un Chrome.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { Medida, Orden } from "./nucleo";
import { escuchar } from "./red";

export type Para = "panel" | "proyeccion" | "plataforma" | "celular" | "transmision";

interface Transporte {
  ordenar(orden: Orden, escritura: [number, number]): void;
  medir(medida: Medida): void;
  /** Escucha esas partes y recién después pide todo. */
  escuchar(partes: string[], llega: (parte: string, valor: unknown) => void): void;
  medio(id: string): string;
}

const NAVEGADOR = import.meta.env.MODE === "navegador";

function porTauri(): Transporte {
  const caer = (e: unknown) => console.error(e);
  return {
    ordenar: (orden, escritura) => void invoke("ordenar", { orden, escritura }).catch(caer),
    medir: (medida) => void invoke("medir", { medida }).catch(caer),
    escuchar(partes, llega) {
      const w = getCurrentWebviewWindow();
      void Promise.all(partes.map((p) => w.listen(p, (e) => llega(p, e.payload)))).then(() => invoke("conectar")).catch(caer);
    },
    medio: (id) => convertFileSrc(id, "medio"),
  };
}

function porHttp(para: Para): Transporte {
  // Cada pedido espera al anterior: las teclas llegan en orden.
  let cola: Promise<unknown> = Promise.resolve();
  const mandar = (ruta: string, cuerpo: unknown) => {
    cola = cola.then(() => fetch(ruta, { method: "POST", body: JSON.stringify(cuerpo) })).then(async (r) => {
      if (!r.ok) console.error(ruta, await r.text());
    });
  };
  return {
    ordenar: (orden, escritura) => mandar(`/ordenar/${escritura.join("/")}`, orden),
    medir: (medida) => mandar(`/medir/${para}`, medida),
    escuchar(partes, llega) {
      const s = new EventSource(`/eventos/${para}`);
      for (const p of partes) s.addEventListener(p, (e) => llega(p, JSON.parse((e as MessageEvent<string>).data)));
    },
    medio: (id) => `/medio/${id}`,
  };
}

/** Un celular o una tablet, por el wifi: miran, y lo que piden va por `red.ts`. */
const porRed = (para: Para): Transporte => ({
  ordenar: () => {},
  medir: () => {},
  escuchar: (partes, llega) => escuchar(para, partes, llega),
  medio: (id) => `/medio/${id}`,
});

const para = (document.documentElement.dataset.pagina ?? "panel") as Para;
/** Es una ventana de la app, no un aparato de afuera. */
export const enVentana = "__TAURI_INTERNALS__" in window;
/** Llega por `red.rs`: hasta acá no viajan los videos. */
export const deAfuera = para === "celular" || para === "transmision" || (para === "plataforma" && !enVentana);
export const transporte = deAfuera ? porRed(para) : NAVEGADOR ? porHttp(para) : porTauri();
