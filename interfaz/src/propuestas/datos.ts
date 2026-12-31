// Datos de ejemplo de las propuestas. No entran en el programa.
// Los versículos son de la Reina-Valera 1909 y las letras, traducciones de
// J. B. Cabrera (1837-1916) y F. Fliedner (1845-1901): dominio público.
// Los números de himno, las duraciones y la iglesia son inventados.
import capitulos from "./capitulos.json";

export type Tipo =
  | "biblia" | "himno" | "anuncio" | "video" | "musica" | "imagen" | "cuenta" | "portada";

export interface Pantalla {
  rotulo: string;
  texto: string;
}

export interface Cosa {
  id: string;
  tipo: Tipo;
  titulo: string;
  /** Renglón chico: autor, versión de la Biblia o de dónde sale. */
  detalle: string;
  pantallas: Pantalla[];
  numero?: number;
  segundos?: number;
  lamina?: string;
  /** Pasaje elegido dentro del capítulo: desde y hasta, contando de cero. */
  tramo?: [number, number];
}

export interface Seccion {
  nombre: string;
  hora: string;
  cosas: Cosa[];
}

type Capitulo = keyof typeof capitulos;

export const CAPITULOS = Object.keys(capitulos) as Capitulo[];

export function pasaje(capitulo: string, desde: number, hasta = desde): Cosa {
  const c = capitulos[capitulo as Capitulo];
  return {
    id: `${capitulo}:${desde}`,
    tipo: "biblia",
    titulo: capitulo,
    detalle: "Reina-Valera 1909",
    lamina: c.lamina,
    tramo: [desde - 1, hasta - 1],
    pantallas: c.versiculos.map((texto, i) => ({ rotulo: String(i + 1), texto })),
  };
}

const himno = (numero: number, titulo: string, detalle: string, estrofas: [string, string][]): Cosa => ({
  id: `h${numero}`,
  tipo: "himno",
  titulo,
  detalle,
  numero,
  pantallas: estrofas.map(([rotulo, texto]) => ({ rotulo, texto })),
});

const coro = "Firmes y adelante, huestes de la fe,\nsin temor alguno, que Jesús nos ve.";
export const HIMNOS: Cosa[] = [
  himno(12, "Santo, santo, santo", "Reginald Heber; trad. J. B. Cabrera", [
    ["Estrofa 1", "¡Santo! ¡Santo! ¡Santo! Señor omnipotente,\nsiempre el labio mío loores te dará.\n¡Santo! ¡Santo! ¡Santo! te adoro reverente,\nDios en tres personas, bendita Trinidad."],
    ["Estrofa 2", "¡Santo! ¡Santo! ¡Santo! en numeroso coro,\nsantos escogidos te adoran sin cesar,\nde alegría llenos, y sus coronas de oro\nrinden ante el trono y el cristalino mar."],
  ]),
  himno(331, "Firmes y adelante", "Sabine Baring-Gould; trad. J. B. Cabrera", [
    ["Estrofa 1", `${coro}\nJefe soberano, Cristo al frente va,\ny la regia enseña tremolando está.`],
    ["Coro", coro],
    ["Estrofa 2", "Al sagrado nombre de nuestro Adalid\ntiembla el enemigo y huye de la lid."],
    ["Coro", coro],
  ]),
  himno(400, "Castillo fuerte", "Martín Lutero; trad. J. B. Cabrera", [
    ["Estrofa 1", "Castillo fuerte es nuestro Dios,\ndefensa y buen escudo;\ncon su poder nos librará\nen este trance agudo."],
  ]),
  himno(74, "Noche de paz", "Joseph Mohr; trad. F. Fliedner", [
    ["Estrofa 1", "Noche de paz, noche de amor,\ntodo duerme en derredor."],
  ]),
];
const h = (n: number) => HIMNOS.find((x) => x.numero === n)!;

const suelta = (tipo: Tipo, id: string, titulo: string, detalle: string, texto = "", segundos?: number): Cosa => ({
  id, tipo, titulo, detalle, segundos, pantallas: [{ rotulo: "", texto }],
});

export const INFORMATIVO = suelta("video", "v1", "Informativo Misionero", "Material de la semana", "", 342);
export const REPASO = suelta("video", "v2", "Repaso de la lección", "Material de la semana", "", 750);
export const PROBAD = suelta("video", "v3", "Probad y Ved", "Material de la semana", "", 195);
export const PORTADA = suelta("portada", "p", "Bienvenida", "Iglesia del Valle", "Iglesia del Valle\nSan Miguel");
const CUENTA = suelta("cuenta", "c", "Cuenta regresiva", "Empezamos en", "Empezamos en", 600);
const ALMUERZO = suelta("anuncio", "a1", "Almuerzo del domingo", "Anuncio", "Almuerzo de la iglesia\nel domingo a las 13");
const MUSICA = suelta("musica", "m1", "Música de llamado", "Suena sin cambiar la pantalla", "", 260);
const PAISAJE = suelta("imagen", "i1", "Foto del campamento", "Imagen", "");

export const SEMANA: Cosa[] = [INFORMATIVO, REPASO, PROBAD];

export const SABADO: Seccion[] = [
  { nombre: "Escuela Sabática", hora: "9:00", cosas: [CUENTA, h(12), INFORMATIVO, REPASO] },
  {
    nombre: "Culto Divino",
    hora: "11:00",
    cosas: [PORTADA, pasaje("Juan 14", 1, 3), h(331), PROBAD, pasaje("Éxodo 20", 8, 11), h(400)],
  },
  { nombre: "Especiales", hora: "", cosas: [MUSICA, ALMUERZO, PAISAJE] },
];

export const VACIO: Seccion[] = SABADO.map((s) => ({ ...s, cosas: [] }));

/** Todo lo que encuentra el buscador, además de la Biblia. */
export const BIBLIOTECA: Cosa[] = [...HIMNOS, INFORMATIVO, REPASO, PROBAD, PORTADA, CUENTA, MUSICA, ALMUERZO, PAISAJE];
