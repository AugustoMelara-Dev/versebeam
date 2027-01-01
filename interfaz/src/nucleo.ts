// El puente con Rust. La lógica está allá: estas páginas dibujan lo que llega
// y avisan lo que hizo el operador. Los tipos son los de
// `crates/versebeam-app/src/vista.rs` y `culto/orden.rs`.
import { useSyncExternalStore } from "react";
import { teclasDe } from "./teclas";
import { transporte } from "./transporte";

// ───────── Lo que se dibuja ─────────

export interface Renglon {
  texto: string;
  /** Lugar y tamaño, en partes del ancho de la pantalla. */
  x: number;
  y: number;
  tam: number;
  alto: number;
  familia: string;
  peso: number;
  marca: number | null;
}

export interface Fondo {
  color: string;
  letra: string;
  lamina: string | null;
  imagen: string | null;
  claro: boolean;
}

export type Clase = "video" | "audio" | "imagen" | "pdf";

export interface Medio {
  envio: number;
  clase: Clase;
  id: string;
  corre: boolean;
  saltos: number;
  desde: number;
  volumen: number;
  pagina: number;
}

export type Cuadro =
  | { tipo: "negro"; detras: Medio | null }
  | {
      tipo: "texto";
      proporcion: number;
      renglones: Renglon[];
      fondo: Fondo;
      logo: { id: string; x: number; y: number; ancho: number; alto: number; placa: string | null } | null;
    }
  | ({ tipo: "medio" } & Medio)
  | { tipo: "cuenta"; titulo: string; fin: number | null; falta: number | null; fondo: Fondo };

export interface Proxima {
  lamina: string | null;
  imagen: string | null;
  medio: Medio | null;
}

export type TipoCosa = "biblia" | "cancion" | "himno" | "portada" | "aviso" | "cuenta" | "momento" | Clase;

export interface Cosa {
  clase: TipoCosa;
  titulo: string;
  numero: number | null;
  segundos: number | null;
  detalle: string | null;
  minutos: number | null;
  hora: number | null;
  /** Un pasaje de varios versículos: si se lee por turnos. */
  turnos: boolean | null;
}

export interface Punto {
  cosa: Cosa;
  fila: number | null;
  i: number;
  cuantas: number;
  desde: number;
  hasta: number;
  libro: number | null;
  capitulo: number;
  lugar: string;
  conMusica: boolean;
  /** Si «Anterior» y «Siguiente» tienen a dónde ir. Solo en vivo. */
  antes: boolean;
  despues: boolean;
}

export interface Estado {
  presentando: boolean;
  hayProyector: boolean;
  desconectado: boolean;
  duplicadas: boolean;
  superpuesta: boolean;
  negro: boolean;
  alAire: boolean;
  vivo: Punto | null;
  listo: Punto | null;
  sigue: Cosa | null;
  /** Por dónde va el culto, si es algo que no se proyecta: oración, sermón… */
  momento: Cosa | null;
  ultimo: number | null;
  seccion: number;
  pregunta: "terminar" | "cerrar" | "duplicadas" | "plantilla" | null;
  formulario: number;
  aviso: { texto: string; deshace: boolean; problema: boolean } | null;
  fondo: "lamina" | "oscuro" | "claro" | "propio";
  tienePropio: boolean;
  tamano: number;
  biblia: string;
  segunda: string | null;
  doble: boolean;
  marcado: boolean;
  porVoz: boolean;
  novedad: string | null;
  sePuedeDeshacer: boolean;
  volumen: number;
  volumenMusica: number;
  /** Los himnos salen con su música. */
  conMusica: boolean;
}

/** Una de las Biblias del programa, o la que abrió la iglesia (`propia`). */
export interface Version {
  id: string;
  nombre: string;
  corto: string;
  detalle: string;
}

export interface Busca {
  consulta: string;
  exacta: boolean;
  marcado: number;
  lista: number;
  hallados: { cosa: Cosa; texto: string }[];
  problema: string | null;
}

/** Algo de la lista de encontrados: cuál lista se veía y en qué lugar. */
export type Tocado = [lista: number, lugar: number];

export type Pagina =
  | { tipo: "inicio" }
  | { tipo: "canciones" | "himnos" | "libros" }
  | { tipo: "capitulo"; titulo: string; biblia: string; libro: number; capitulo: number; versiculos: string[]; falta: string | null }
  | { tipo: "letra"; cosa: Cosa; autor: string; letra: string; pie: boolean; estrofas: [string, string][]; conMusica: boolean; conVideo: boolean; sigue: boolean }
  | { tipo: "cosa"; cosa: Cosa; paginas: number | null; falta: string | null; id: string | null };

export interface Fila extends Cosa {
  id: number;
  medir: string | null;
  /** El archivo no está donde estaba. */
  noEsta: boolean;
  roto: boolean;
}

export interface Seccion {
  nombre: string;
  hora: string;
  filas: Fila[];
}

export interface Propuesta extends Cosa {
  id: string;
  que: "informativo" | "repaso" | "promocion" | "probad" | "otro";
  porque: string;
  seccion: number;
  elegida: boolean;
}

export interface Tiempos {
  video: { corre: boolean; segundos: number; total: number | null; fin: number | null; falta: number | null; termino: boolean } | null;
  musica: {
    envio: number; id: string; titulo: string; corre: boolean; segundos: number; total: number | null; saltos: number; desde: number;
    /** La letra puede ir sola con la música, y si va. */
    puedeSeguir: boolean; sigue: boolean;
  } | null;
}

export interface Ajustes {
  idioma: string;
  abiertos: boolean;
  faltaIglesia: boolean;
  nombre: string;
  ciudad: string;
  logo: [string, string | null] | null;
  esquina: boolean;
  color: string | null;
  corregido: boolean;
  foto: string | null;
  moderna: boolean;
  centro: boolean;
  novedades: boolean;
  colores: string[];
  himnario: { carpeta: string; letras: number; audios: number; videos: number; sinLetra: number[]; sinAudio: number[]; rotas: string[]; sinUsar: string[]; cuantosSinUsar: number; ppt: boolean; otro: boolean } | null;
  pantallas: { id: number; ancho: number; alto: number; panel: boolean; proyector: boolean }[];
  version: string;
  muestra: Cuadro | null;
  portada: Cuadro | null;
  biblias: Version[];
  /** Si el programa está a la vista; `null`: cuando tenga algo. */
  verPrograma: boolean | null;
}

/** Algo que se puede mandar desde el celular. */
export interface Ofrecida extends Cosa {
  id: number | null;
  huella: string;
  texto: string;
}

export interface Lejos {
  celular: boolean;
  red: { direccion: string | null; otras: string[]; pin: string; aparatos: number; espera: boolean; problema: string | null; local: string | null };
  qr: { lado: number; camino: string } | null;
  plataforma: number | null;
  /** Su número, cuál es, ancho y alto. */
  libres: [number, number, number, number][];
  mensaje: string;
  fin: number | null;
}

/** Libro, capítulo y versículo. */
export type Lugar = [number, number, number];

export interface Partes {
  cuadro: [number, Cuadro];
  proxima: Proxima | null;
  busca: [number, Busca, number];
  monitor: Cuadro;
  previa: Cuadro | null;
  estado: Estado;
  pagina: Pagina;
  tiempos: Tiempos;
  programa: Seccion[];
  /** Los himnos: número, título, si tiene letra, si tiene música y si tiene video. */
  cantos: { canciones: [string, string][]; himnos: [number, string, boolean, boolean, boolean][]; incluidos: number };
  /** Cada libro de la Biblia y cuántos capítulos tiene. */
  libros: [string, number][];
  mostrados: Cosa[];
  voz: { como: "apagada" | "pregunta" | "bajando" | "escuchando"; texto: string; va: number };
  guardados: [string, string][] | null;
  /** Se quiso guardar con un nombre que ya está: cómo se escribió y cuál es. */
  yaHay: [string, string] | null;
  /** Lo que no se pudo escribir en el disco, mientras dure. */
  sinGuardar: { texto: string; falta: string } | null;
  pegados: { lugar: Lugar; cita: string; version: string; texto: string }[] | null;
  guia: { consulta: string; hechas: number; cuadro: Cuadro; previa: Cuadro | null } | null;
  ajustes: Ajustes;
  semana: { carpeta: string; propia: boolean; nuevas: number; propuestas: Propuesta[] };
  fotograma: string | null;
  lejos: Lejos;
  plataforma: { idioma: string; negro: boolean; vivo: Punto | null; momento: Cosa | null; sigue: Cosa | null; despues: string | null; mensaje: string; fin: number | null };
  celular: { idioma: string; iglesia: string; cuadro: number; presentando: boolean; negro: boolean; vivo: Punto | null; momento: number | null; sigue: number | null };
  transmision: { renglones: string[]; pie: string } | null;
  ofrecidas: [string, Ofrecida[]][];
  /** Solo con `--medir`: el último cuadro que se vio y el ritmo de la proyección. */
  medicion: { pintado: number; vuelta: number; ritmo: number; video: number };
  /** El reloj del culto y la hora, en milisegundos. */
  hora: [number, number];
}

// ───────── Lo que se pide ─────────

/** Los programas para empezar, en el orden en que se ofrecen. */
export const PLANTILLAS = ["sabado", "breve", "cena", "oracion", "jovenes", "campana"] as const;

type Simple<T extends string> = { tipo: T };

export type Accion =
  | Simple<
      | "enter" | "mandar" | "apagar" | "volver" | "escape" | "presentar" | "confirmar" | "cancelar" | "extender"
      | "prepararPortada" | "loDeAntes" | "deshacer" | "rehacer" | "vaciarPrograma" | "verCanciones" | "otroFondo" | "doble"
      | "intercambiar" | "quitarSegunda" | "marcarFrase" | "quitarMarca" | "pausa" | "pausaMusica" | "pararMusica"
    >
  | { tipo: "escribir"; texto: string }
  | { tipo: "marcar" | "paso" | "delPrograma" | "empezar" | "capitulo" | "letra"; paso: number }
  | { tipo: "elegirHallado"; cual: Tocado }
  | { tipo: "prepararMostrado"; cual: number }
  /** Lo deja listo y lo manda, en un solo gesto. */
  | { tipo: "ya"; cual: Tocado | null }
  | { tipo: "ver"; que: "inicio" | "biblia" | "libros" | "himnos" | "canciones" }
  | { tipo: "abrirCapitulo"; libro: number; capitulo: number }
  | { tipo: "conMusica" | "seguirMusica"; si: boolean }
  | { tipo: "elegirPantalla" | "tocarFila" | "enterEnFila" | "quitar" | "llenarMomento"; id: number }
  | { tipo: "porTurnos"; id: number | null }
  | { tipo: "usarPlantilla"; cual: (typeof PLANTILLAS)[number] }
  | { tipo: "clic"; versiculo: number; extender: boolean }
  | { tipo: "tocarEstrofa"; estrofa: number }
  | { tipo: "prepararCancion"; titulo: string; estrofa: number }
  | { tipo: "prepararHimno" | "musicaDeHimno" | "videoDeHimno"; numero: number }
  | { tipo: "agregar"; seccion: number | null }
  | { tipo: "agregarHallado"; cual: Tocado; seccion: number | null }
  | { tipo: "agregarAviso"; seccion: number; titulo: string; texto: string }
  | { tipo: "agregarCuenta"; seccion: number; titulo: string; minutos: number | null; hora: number | null }
  | { tipo: "agregarMomento"; seccion: number; nombre: string; quien: string; minutos: number | null }
  | { tipo: "agregarPortada" | "quitarSeccion"; seccion: number }
  | { tipo: "corregir"; id: number; titulo: string; texto: string; minutos: number | null; hora: number | null }
  | { tipo: "pegarCitas"; texto: string; seccion: number | null }
  | { tipo: "mover"; id: number; seccion: number; antesDe: number | null }
  | { tipo: "correr"; id: number; paso: number }
  | { tipo: "nombrarSeccion"; seccion: number; nombre: string; hora: string }
  | { tipo: "agregarSeccion"; nombre: string }
  | { tipo: "moverSeccion"; seccion: number; paso: number }
  | { tipo: "abrirCancion" | "borrarCancion"; titulo: string }
  | { tipo: "guardarCancion"; antes: string | null; titulo: string; autor: string; letra: string; pie: boolean }
  | { tipo: "formulario"; cual: number }
  | { tipo: "elegirFondo"; fondo: string }
  | { tipo: "ir" | "irMusica"; segundos: number }
  | { tipo: "volumen" | "volumenMusica"; volumen: number };

export type Orden =
  | Accion
  | Simple<
      | "elegirLogo" | "quitarLogo" | "elegirFoto" | "quitarFondo" | "exportar" | "importar" | "importarCanciones"
      | "elegirSegunda" | "abrirBiblia" | "elegirHimnario" | "quitarHimnario" | "leerHimnario" | "verGuardados" | "abrirGuia"
      | "cerrarGuia" | "microfono" | "actualizar" | "verSemana" | "noSemana" | "elegirCarpetaSemana" | "semanaEnDescargas"
      | "echarCelulares" | "verPegados"
    >
  | { tipo: "iglesia"; nombre: string; ciudad: string }
  | { tipo: "usarBiblia"; cual: string; segunda?: boolean }
  | { tipo: "esquina" | "novedades" | "verPrograma" | "verAjustes" | "bajarVoz" | "celular"; si: boolean }
  | { tipo: "color"; hex: string }
  | { tipo: "apariencia"; moderna: boolean; centro: boolean }
  | { tipo: "agregarArchivos"; seccion: number | null }
  | { tipo: "comoAgregar"; seccion: number }
  | { tipo: "guardarPrograma"; nombre: string; reemplazar: boolean }
  | { tipo: "abrirPrograma" | "borrarPrograma"; nombre: string }
  | { tipo: "agregarSemana"; elegidas: { id: string; seccion: number }[] }
  | { tipo: "pegarVersiculos"; version: string; texto: string }
  | { tipo: "quitarPegado"; lugar: Lugar }
  | { tipo: "otraDireccion"; ip: string }
  | { tipo: "plataforma"; id: number | null }
  | { tipo: "mensaje"; texto: string }
  | { tipo: "tiempoDeHablar"; minutos: number | null }
  | { tipo: "practicar"; accion: Accion }
  | { tipo: "resaltarEn"; desde: [number, number]; hasta: [number, number] };

export type Medida =
  | { tipo: "pintado"; cuadro: number }
  | { tipo: "avance"; envio: number; segundos: number; total: number }
  | { tipo: "termino" | "fallo"; envio: number }
  | { tipo: "paginas"; id: string; cuantas: number }
  | { tipo: "duracion"; id: string; segundos: number }
  | { tipo: "roto"; id: string }
  | { tipo: "fotograma"; envio: number; datos: string }
  | { tipo: "ritmo"; porSegundo: number; perdidos: number }
  | { tipo: "pasos"; pasos: [que: string, hora: number][] }
  | { tipo: "medicion"; filas: Medido[] }
  | { tipo: "tecla"; tecla: string };

/** Un renglón de la tabla de `--medir`. */
export interface Medido {
  que: string;
  unidad: "ms" | "cps";
  meta: number | null;
  valores: number[];
}

// ───────── El estado de la página ─────────

const partes: Partial<Partes> = {};
const oyentes = new Map<keyof Partes, Set<() => void>>();

/** Los avisos de Rust nombran las teclas de Windows. */
const nombrarTeclas = (e: Estado) => { if (e.aviso) e.aviso.texto = teclasDe(e.aviso.texto); };

/** Escucha esas partes; `listo` corre la primera vez que están todas. */
export function conectar(nombres: (keyof Partes)[], listo: () => void) {
  const faltan = new Set(nombres);
  transporte.escuchar(nombres, (p, v) => {
    const parte = p as keyof Partes;
    if (parte === "estado") nombrarTeclas(v as Estado);
    (partes as Record<string, unknown>)[parte] = v;
    oyentes.get(parte)?.forEach((f) => f());
    if (faltan.delete(parte) && !faltan.size) listo();
  });
}

export function alCambiar(parte: keyof Partes, f: () => void) {
  const s = oyentes.get(parte) ?? new Set();
  oyentes.set(parte, s.add(f));
  return () => void s.delete(f);
}

export const leer = <P extends keyof Partes>(p: P) => partes[p] as Partes[P];

/** Una parte del estado. Se redibuja solo lo que la usa, cuando cambia. */
export function usar<P extends keyof Partes>(p: P): Partes[P] {
  return useSyncExternalStore((f) => alCambiar(p, f), () => leer(p));
}

/** Algo chico de una parte: no se redibuja por el resto. Tiene que ser un valor simple. */
export function usarDe<P extends keyof Partes, V extends string | number | boolean | null>(p: P, f: (x: Partes[P]) => V): V {
  return useSyncExternalStore((g) => alCambiar(p, g), () => f(leer(p)));
}

let escrituras = 0;
/** Cuántas veces se escribió en el buscador. Lo que dice Rust vale si ya las leyó todas. */
export const escritura = () => escrituras;

let vistos = 0;
/** El campo ya muestra ese cambio que hizo Rust: lo que se escriba va sobre eso. */
export const verCambio = (n: number) => void (vistos = n);

export function haz(orden: Orden) {
  if (orden.tipo === "escribir") escrituras++;
  transporte.ordenar(orden, [escrituras, vistos]);
}

let desfase = 0;
/** La hora de la computadora del culto, aunque la tablet tenga otra. */
export const ahora = () => Date.now() + desfase;
export const ponerEnHora = (hora: number) => void (desfase = hora - Date.now());

/** La app se abrió con `--medir`: se usa sola y se toma el tiempo. */
export const midiendo = "MIDIENDO" in window;
export const medir = (m: Medida) => transporte.medir(m);

const pasos: [string, number][] = [];
/** Midiendo la apertura: cuándo terminó cada cosa de la página. */
export const anotarPaso = (que: string) => void ("ABRIENDO" in window && pasos.push([que, Date.now()]));
/** El panel ya se ve. */
export function yaSeVe() {
  if (pasos.length) medir({ tipo: "pasos", pasos });
  medir({ tipo: "pintado", cuadro: 0 });
}
export const urlDe = (id: string) => transporte.medio(id);
