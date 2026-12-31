// Los textos son los del núcleo: una sola tabla por idioma, para toda la app.
import en from "../../crates/versebeam-core/textos/en.toml?raw";
import es from "../../crates/versebeam-core/textos/es.toml?raw";
import { teclasDe } from "./teclas";

function tabla(toml: string) {
  const t = new Map<string, string>();
  for (const l of toml.split("\n")) {
    const i = l.indexOf(" = ");
    if (i > 0 && !l.startsWith("#")) t.set(l.slice(0, i), teclasDe(JSON.parse(l.slice(i + 3)) as string));
  }
  return t;
}

const TABLAS: Record<string, () => Map<string, string>> = { es: () => tabla(es), en: () => tabla(en) };
let actual = new Map<string, string>();
export let idioma = "";

export function elegirIdioma(codigo: string) {
  if (codigo === idioma) return;
  idioma = codigo;
  actual = (TABLAS[codigo] ?? TABLAS.es!)();
  document.documentElement.lang = codigo;
}

/** El texto de esa clave. Cada `{}` se llena, en orden. */
export function t(clave: string, ...partes: (string | number)[]) {
  let i = 0;
  return (actual.get(clave) ?? clave).replace(/\{\}/g, () => String(partes[i++] ?? ""));
}
