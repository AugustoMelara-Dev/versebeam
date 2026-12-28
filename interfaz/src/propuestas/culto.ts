// La lógica de las tres propuestas. En el programa esto vive en Rust; acá
// alcanza para probar cada pantalla con el teclado.
//
// La promesa: `vivo`, `negro` y `fondoVivo` solo cambian con mandar, avanzar,
// retroceder, ir a un punto del video, negro y volver. Escribir, buscar, hacer
// clic y elegir el fondo preparan.
import { BIBLIOTECA, CAPITULOS, type Cosa, INFORMATIVO, HIMNOS, pasaje, SABADO, type Seccion, VACIO } from "./datos";

export interface Punto {
  cosa: Cosa;
  i: number;
  parte: number;
}

export interface Reproduccion {
  t: number;
  corre: boolean;
}

export type Momento = "vacio" | "preparado" | "vivo" | "video";
export type Fondo = "lamina" | "oscuro" | "claro";

export interface Estado {
  programa: Seccion[];
  vivo: Punto | null;
  negro: boolean;
  listo: Punto | null;
  /** Lo que estaba listo antes de empezar a escribir. */
  antes: Punto | null;
  /** Lo que se está mirando en el panel. */
  abierta: Cosa | null;
  consulta: string;
  hallados: Cosa[];
  /** La consulta nombra una sola cosa: `jn316`, `h331`. Queda lista sola. */
  exacta: boolean;
  marcado: number;
  video: Reproduccion;
  musica: (Reproduccion & { cosa: Cosa }) | null;
  /** En negro: el video corría y vuelve corriendo. */
  corria: boolean;
  volumen: number;
  /** El fondo de lo próximo que se mande y el de lo que está en vivo. */
  fondo: Fondo;
  fondoVivo: Fondo;
  /** `deshace`: el botón «Deshacer» del aviso vuelve atrás eso mismo. */
  aviso: { texto: string; deshace: boolean } | null;
  /** El programa antes de cada cambio, lo último al final. */
  historia: Seccion[][];
  /** Por dónde va el programa: el lugar de lo último suyo que salió. */
  ultimo: number;
}

export type Accion =
  | { a: "escribir"; texto: string }
  | { a: "marcar"; paso: number }
  | { a: "enter" }
  | { a: "mandar" }
  | { a: "preparar"; cosa: Cosa; i?: number }
  | { a: "paso"; paso: 1 | -1 }
  | { a: "delPrograma"; paso: 1 | -1 }
  | { a: "apagar" }
  | { a: "volver" }
  | { a: "empezar"; paso: 1 | -1 }
  | { a: "escape" }
  | { a: "pausa" }
  | { a: "ir"; t: number }
  | { a: "volumen"; v: number }
  | { a: "pausaMusica" }
  | { a: "fondo"; fondo: Fondo }
  | { a: "agregar"; cosa: Cosa; seccion?: number }
  | { a: "quitar"; id: string }
  | { a: "mover"; id: string; antesDe: string | null; seccion: number }
  | { a: "correr"; id: string; paso: 1 | -1 }
  | { a: "deshacer" }
  | { a: "armar" }
  | { a: "tic"; s: number };

const MAX = 165;

/** Un versículo largo sale en partes parejas, cortado donde respira. */
export function partes(texto: string): string[] {
  if (texto.includes("\n") || texto.length <= MAX) return [texto];
  const n = Math.ceil(texto.length / MAX);
  const r: string[] = [];
  let resto = texto;
  for (let k = n; k > 1; k--) {
    const meta = resto.length / k;
    let mejor = -1;
    for (const m of resto.matchAll(/[.;:,?!]\s/g)) {
      const p = m.index + 1;
      if (mejor < 0 || Math.abs(p - meta) < Math.abs(mejor - meta)) mejor = p;
    }
    if (mejor < 0) break;
    r.push(resto.slice(0, mejor).trim());
    resto = resto.slice(mejor).trim();
  }
  return [...r, resto];
}

export const textoDe = (p: Punto) => partes(p.cosa.pantallas[p.i]?.texto ?? "")[p.parte] ?? "";
export const enTiempo = (c: Cosa) => c.tipo === "video" || c.tipo === "cuenta";
export const punto = (cosa: Cosa, i = cosa.tramo?.[0] ?? 0): Punto => ({ cosa, i, parte: 0 });

/** Cómo se llama la cosa entera: «Juan 14:1-3», «331 · Firmes y adelante». */
export function nombre(c: Cosa): string {
  if (c.tramo) return `${c.titulo}:${c.tramo[0] + 1}${c.tramo[1] > c.tramo[0] ? `-${c.tramo[1] + 1}` : ""}`;
  return c.titulo;
}

/** Lo que se ve justo ahora: «Juan 14:2», «Firmes y adelante». */
export const nombrePunto = (p: Punto) => (p.cosa.tramo ? `${p.cosa.titulo}:${p.i + 1}` : p.cosa.titulo);

/** Por dónde va: «Estrofa 1 · 1 de 4». */
export function lugar(p: Punto): string {
  const total = p.cosa.pantallas.length;
  if (p.cosa.tipo === "biblia") {
    const n = partes(p.cosa.pantallas[p.i]?.texto ?? "").length;
    return n > 1 ? `Parte ${p.parte + 1} de ${n}` : `Versículo ${p.i + 1} de ${total}`;
  }
  if (p.cosa.tipo === "himno") return `${p.cosa.pantallas[p.i]?.rotulo} · ${p.i + 1} de ${total}`;
  return p.cosa.detalle;
}

export const reloj = (s: number) => {
  const n = Math.max(0, Math.round(s));
  return `${Math.floor(n / 60)}:${String(n % 60).padStart(2, "0")}`;
};

const llano = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

const LIBROS: [RegExp, string][] = [
  [/^(jn|ju|juan)$/, "Juan"], [/^(ex|exo|exodo)$/, "Éxodo"], [/^(sal|salmo|salmos)$/, "Salmos"],
  [/^(he|heb|hebreos)$/, "Hebreos"], [/^(ap|apoc|apocalipsis)$/, "Apocalipsis"], [/^(is|isa|isaias)$/, "Isaías"],
];

function cita(q: string): Cosa | null {
  const m = /^([a-z]+)\.?\s*(\d+)(?:[\s:.]+(\d+)(?:\s*-\s*(\d+))?)?$/.exec(llano(q).trim());
  const libro = m && LIBROS.find(([r]) => r.test(m[1]!))?.[1];
  if (!m || !libro) return null;
  const hay = (c: string, v: string, w?: string) => {
    const cap = `${libro} ${c}`;
    if (!(CAPITULOS as string[]).includes(cap)) return null;
    const n = pasaje(cap, 1).pantallas.length;
    return Number(v) >= 1 && Number(v) <= n ? pasaje(cap, Number(v), w ? Math.min(Number(w), n) : Number(v)) : null;
  };
  if (m[3]) return hay(m[2]!, m[3], m[4]);
  for (let k = 1; k < m[2]!.length; k++) {
    const r = hay(m[2]!.slice(0, k), m[2]!.slice(k));
    if (r) return r;
  }
  return hay(m[2]!, "1");
}

export function buscar(q: string): { hallados: Cosa[]; exacta: boolean } {
  const t = llano(q).trim();
  if (!t) return { hallados: [], exacta: false };
  const c = cita(q);
  if (c) return { hallados: [c], exacta: true };
  const n = /^h\s?(\d+)$/.exec(t);
  if (n) {
    const h = HIMNOS.find((x) => x.numero === Number(n[1]));
    return h ? { hallados: [h], exacta: true } : { hallados: [], exacta: false };
  }
  if (t.length < 2) return { hallados: [], exacta: false };
  const palabras = t.split(/\s+/);
  const tiene = (s: string) => palabras.every((p) => llano(s).includes(p));
  const cosas = BIBLIOTECA.filter((x) => tiene(`${x.titulo} ${x.pantallas.map((p) => p.texto).join(" ")}`));
  const versos = CAPITULOS.flatMap((cap) =>
    pasaje(cap, 1).pantallas.flatMap((p, i) => (tiene(p.texto) ? [pasaje(cap, i + 1)] : [])),
  );
  return { hallados: [...cosas.slice(0, 5), ...versos.slice(0, 6)], exacta: false };
}

/** Una cita a medio escribir: todavía no hay nada que decir. */
export const aMedias = (q: string) => {
  const t = llano(q).trim();
  return t.length < 2 || LIBROS.some(([r]) => r.test(t)) || /^h\s?\d*$/.test(t);
};

export const todas = (p: Seccion[]) => p.flatMap((s) => s.cosas);

/** Lo que viene en el programa después de lo que está listo o en vivo. */
export function sigue(e: Estado, paso = 1): Cosa | null {
  const lista = todas(e.programa);
  const donde = (p: Punto | null) => (p ? lista.findIndex((c) => c.id === p.cosa.id) : -1);
  const k = [donde(e.listo), donde(e.vivo)].find((n) => n >= 0) ?? e.ultimo;
  return lista[k + paso] ?? null;
}

export function inicial(m: Momento): Estado {
  const e: Estado = {
    programa: m === "vacio" ? VACIO : SABADO,
    vivo: null, negro: false, listo: null, antes: null, abierta: null,
    consulta: "", hallados: [], exacta: false, marcado: 0,
    video: { t: 0, corre: false }, corria: false, musica: null, volumen: 80,
    fondo: "lamina", fondoVivo: "lamina", aviso: null, historia: [], ultimo: -1,
  };
  const s = todas(SABADO);
  if (m === "preparado") return { ...e, listo: punto(s[1]!), abierta: s[1]! };
  if (m === "vivo") {
    const juan = s.find((c) => c.titulo === "Juan 14")!;
    const firmes = s.find((c) => c.numero === 331)!;
    return { ...e, vivo: punto(juan), ultimo: s.indexOf(juan), listo: punto(firmes), abierta: firmes };
  }
  if (m === "video") return { ...e, vivo: punto(INFORMATIVO), ultimo: s.indexOf(INFORMATIVO), video: { t: 128, corre: true }, abierta: INFORMATIVO };
  return e;
}

function mandar(e: Estado): Estado {
  if (!e.listo) return e;
  const limpio = { listo: null, antes: null, consulta: "", hallados: [], exacta: false, marcado: 0, aviso: null };
  if (e.listo.cosa.tipo === "musica") return { ...e, ...limpio, musica: { cosa: e.listo.cosa, t: 0, corre: true } };
  const lugar = todas(e.programa).findIndex((c) => c.id === e.listo?.cosa.id);
  return {
    ...e, ...limpio, vivo: e.listo, negro: false, fondoVivo: e.fondo, ultimo: lugar < 0 ? e.ultimo : lugar, abierta: e.listo.cosa,
    video: { t: 0, corre: enTiempo(e.listo.cosa) },
  };
}

function preparar(e: Estado, cosa: Cosa, i?: number): Estado {
  const listo = punto(cosa, i);
  return { ...e, aviso: null, listo, antes: null, abierta: cosa, consulta: "", hallados: [], exacta: false, marcado: 0 };
}

/** Cambia el programa: se puede deshacer y no se pierde por dónde iba. */
function cambiar(e: Estado, programa: Seccion[], texto: string): Estado {
  return { ...reubicar(e, programa), historia: [...e.historia, e.programa], aviso: { texto, deshace: true } };
}

function reubicar(e: Estado, programa: Seccion[]): Estado {
  const id = todas(e.programa)[e.ultimo]?.id;
  const k = todas(programa).findIndex((c) => c.id === id);
  return { ...e, programa, ultimo: k < 0 ? Math.max(-1, e.ultimo - 1) : k };
}

const sin = (p: Seccion[], id: string) => p.map((s) => ({ ...s, cosas: s.cosas.filter((c) => c.id !== id) }));

export function reducir(e: Estado, x: Accion): Estado {
  switch (x.a) {
    case "escribir": {
      const { hallados, exacta } = buscar(x.texto);
      const antes = e.consulta ? e.antes : e.listo;
      const listo = exacta ? punto(hallados[0]!) : antes;
      return {
        ...e, consulta: x.texto, hallados, exacta, antes, listo, marcado: 0, aviso: null,
        abierta: exacta ? hallados[0]! : x.texto ? e.abierta : (antes?.cosa ?? e.vivo?.cosa ?? e.abierta),
      };
    }
    case "marcar":
      return e.hallados.length
        ? { ...e, marcado: (e.marcado + x.paso + e.hallados.length) % e.hallados.length }
        : e;
    case "enter":
      if (e.consulta && !e.exacta) {
        const c = e.hallados[e.marcado];
        return c ? preparar(e, c) : e;
      }
      return mandar(e);
    case "mandar":
      return mandar(e);
    case "preparar":
      return preparar(e, x.cosa, x.i);
    case "paso": {
      if (!e.vivo || e.negro || enTiempo(e.vivo.cosa)) return e;
      const { cosa, i, parte } = e.vivo;
      const n = partes(cosa.pantallas[i]?.texto ?? "").length;
      if (parte + x.paso >= 0 && parte + x.paso < n) return { ...e, vivo: { cosa, i, parte: parte + x.paso } };
      const j = i + x.paso;
      if (j < 0 || j >= cosa.pantallas.length) return e;
      const ultima = x.paso < 0 ? partes(cosa.pantallas[j]!.texto).length - 1 : 0;
      return { ...e, vivo: { cosa, i: j, parte: ultima } };
    }
    case "delPrograma": {
      const c = sigue(e, x.paso);
      return c ? preparar(e, c) : e;
    }
    // Repetido, sigue en negro. Volver es otro gesto.
    case "apagar":
      return e.vivo && !e.negro ? { ...e, negro: true, corria: e.video.corre, video: { ...e.video, corre: false } } : e;
    case "volver":
      return e.negro ? { ...e, negro: false, video: { ...e.video, corre: e.corria } } : e;
    case "empezar": {
      const i = (e.listo?.i ?? 0) + x.paso;
      return e.listo?.cosa.pantallas[i] ? { ...e, listo: { cosa: e.listo.cosa, i, parte: 0 } } : e;
    }
    case "escape":
      return e.consulta ? reducir(e, { a: "escribir", texto: "" }) : reducir(e, { a: "apagar" });
    case "pausa": {
      if (!e.vivo || !enTiempo(e.vivo.cosa) || e.negro) return e;
      const termino = e.video.t >= (e.vivo.cosa.segundos ?? 0);
      return { ...e, video: termino ? { t: 0, corre: true } : { ...e.video, corre: !e.video.corre } };
    }
    case "ir":
      return { ...e, video: { ...e.video, t: x.t } };
    case "volumen":
      return { ...e, volumen: x.v };
    case "pausaMusica":
      return e.musica ? { ...e, musica: { ...e.musica, corre: !e.musica.corre } } : e;
    case "fondo":
      return { ...e, fondo: x.fondo };
    case "agregar": {
      if (todas(e.programa).some((c) => c.id === x.cosa.id)) return { ...e, aviso: { texto: `${nombre(x.cosa)} ya está en el programa`, deshace: false } };
      const deVideo = x.cosa === INFORMATIVO || x.cosa.titulo === "Repaso de la lección";
      const k = x.seccion ?? (deVideo ? 0 : 1);
      const programa = e.programa.map((s, j) => (j === k ? { ...s, cosas: [...s.cosas, x.cosa] } : s));
      return cambiar(e, programa, `${nombre(x.cosa)} está en ${e.programa[k]?.nombre}`);
    }
    case "quitar": {
      const c = todas(e.programa).find((y) => y.id === x.id);
      return c ? cambiar(e, sin(e.programa, x.id), `${nombre(c)} ya no está en el programa`) : e;
    }
    case "mover": {
      const c = todas(e.programa).find((y) => y.id === x.id);
      if (!c || x.id === x.antesDe) return e;
      const programa = sin(e.programa, x.id).map((s, j) => {
        if (j !== x.seccion) return s;
        const k = s.cosas.findIndex((y) => y.id === x.antesDe);
        const cosas = [...s.cosas];
        cosas.splice(k < 0 ? cosas.length : k, 0, c);
        return { ...s, cosas };
      });
      return cambiar(e, programa, `${nombre(c)} cambió de lugar`);
    }
    case "correr": {
      const s = e.programa.findIndex((y) => y.cosas.some((c) => c.id === x.id));
      const cosas = e.programa[s]?.cosas ?? [];
      const k = cosas.findIndex((c) => c.id === x.id);
      // En la punta de una sección pasa a la de al lado.
      if (x.paso < 0 && k === 0) return s > 0 ? reducir(e, { a: "mover", id: x.id, antesDe: null, seccion: s - 1 }) : e;
      if (x.paso > 0 && k === cosas.length - 1) {
        const otra = e.programa[s + 1];
        return otra ? reducir(e, { a: "mover", id: x.id, antesDe: otra.cosas[0]?.id ?? null, seccion: s + 1 }) : e;
      }
      return reducir(e, { a: "mover", id: x.id, antesDe: cosas[x.paso < 0 ? k - 1 : k + 2]?.id ?? null, seccion: s });
    }
    case "deshacer":
      return e.historia.length
        ? { ...reubicar(e, e.historia.at(-1)!), historia: e.historia.slice(0, -1), aviso: null }
        : e;
    case "armar":
      return cambiar(e, SABADO, "Se copió el programa del sábado pasado");
    case "tic": {
      const fin = e.vivo?.cosa.segundos ?? 0;
      const t = e.video.corre ? Math.min(e.video.t + x.s, fin) : e.video.t;
      const m = e.musica?.corre ? { ...e.musica, t: e.musica.t + x.s } : e.musica;
      return {
        ...e, video: { t, corre: e.video.corre && t < fin },
        musica: m && m.t >= (m.cosa.segundos ?? 0) ? null : m,
      };
    }
  }
}

