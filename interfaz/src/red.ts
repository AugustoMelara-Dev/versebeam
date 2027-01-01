// El celular y la tablet hablan con Rust por el wifi (`red.rs`). Si se corta,
// la página lo dice y sigue probando: el proyector no se entera.
import { useSyncExternalStore } from "react";

/** `pin`: falta escribirlo. `cortada`: no se sabe qué está pasando allá. */
export type Conexion = "entrando" | "pin" | "bien" | "cortada";

let conexion: Conexion = "entrando";
const oyentes = new Set<() => void>();
const poner = (c: Conexion) => {
  if (c === conexion) return;
  conexion = c;
  oyentes.forEach((f) => f());
};
export const usarConexion = () => useSyncExternalStore((f) => (oyentes.add(f), () => void oyentes.delete(f)), () => conexion);

// La hora del culto. La página no puede saber cuánto tardó cada aviso en
// llegar: se queda con el que llegó más rápido, y a lo sumo cree que es más
// temprano. Una orden vieja nunca parece nueva.
let atraso = -Infinity;
export const cuando = () => Math.floor(performance.now() + atraso);

/** Allá avisan la hora cada dos segundos. Sin eso, algo se cortó. */
const SILENCIO = 6000;

let abrir = () => {};

export function escuchar(para: string, partes: string[], llega: (parte: string, valor: unknown) => void) {
  let s: EventSource | null = null;
  let guardia = 0;
  const vive = () => {
    clearTimeout(guardia);
    guardia = window.setTimeout(() => {
      poner("cortada");
      // Un wifi que se fue y volvió puede dejar la conexión vieja colgada.
      abrir();
    }, SILENCIO);
  };
  abrir = () => {
    s?.close();
    const este = new EventSource(`/eventos/${para}`);
    s = este;
    atraso = -Infinity;
    vive();
    for (const p of new Set([...partes, "hora"]))
      este.addEventListener(p, (e) => {
        if (s !== este) return;
        const valor: unknown = JSON.parse((e as MessageEvent<string>).data);
        if (p === "hora") {
          atraso = Math.max(atraso, (valor as [number, number])[0] - performance.now());
          poner("bien");
        }
        vive();
        llega(p, valor);
      });
    este.onerror = () => {
      if (s !== este || este.readyState !== EventSource.CLOSED) return;
      // Cerrada del todo: o falta el PIN, o no contestó nadie.
      fetch("/buscar?q=").then(
        (r) => {
          if (r.status !== 401) return poner("cortada");
          clearTimeout(guardia);
          poner("pin");
        },
        () => poner("cortada"),
      );
    };
  };
  abrir();
  // Al volver a la página se mira de nuevo, sin esperar.
  document.addEventListener("visibilitychange", () => document.visibilityState === "visible" && conexion === "cortada" && abrir());
}

/** El error es la clave de su texto. */
export async function entrar(pin: string): Promise<[string, ...string[]] | null> {
  const r = await fetch("/entrar", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ pin }) }).catch(() => null);
  if (!r) return ["celular.sin_conexion"];
  if (r.ok) {
    abrir();
    return null;
  }
  if (r.status === 429) return ["celular.pin_espera", await r.text()];
  return [r.status === 409 ? "celular.llena" : "celular.pin_mal"];
}

/** Manda una orden. Devuelve por qué no se cumplió; vacío si no se sabe: pudo
 *  llegar y perderse la respuesta. */
export async function pedir(orden: object, hora: number): Promise<string | null> {
  const corta = new AbortController();
  const reloj = setTimeout(() => corta.abort(), 4000);
  try {
    const r = await fetch("/orden", { method: "POST", body: JSON.stringify({ cuando: hora, orden }), signal: corta.signal });
    return r.ok ? null : (await r.text()) || "";
  } catch {
    return "";
  } finally {
    clearTimeout(reloj);
  }
}
