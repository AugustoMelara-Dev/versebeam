// `versebeam --medir`: la app se usa sola, por las mismas teclas que un
// operador, y anota cuánto tarda. Se carga solo cuando se mide.
import { alCambiar, escritura, haz, leer, medir, type Medido } from "@/nucleo";

/** El próximo cuadro. Con una sola pantalla la proyección tapa el panel, y en
 *  una Mac una ventana tapada no dibuja: NaN, en vez de esperar para siempre. */
const cuadro = () => new Promise<number>((r) => {
  const reloj = setTimeout(() => r(NaN), 500);
  requestAnimationFrame((t) => { clearTimeout(reloj); r(t); });
});
/** Lo dibujado ya está en la pantalla: el primer lugar libre después del cuadro. */
const aLaVista = async () => {
  if (Number.isNaN(await cuadro())) return NaN;
  await new Promise((r) => {
    const c = new MessageChannel();
    c.port1.onmessage = r;
    c.port2.postMessage(0);
  });
  return performance.now();
};
const espera = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Espera a que sea cierto, mirando cada vez que llega esa parte. */
function hasta(parte: "busca" | "medicion" | "estado", si: () => boolean, ms = 3000) {
  return new Promise<boolean>((r) => {
    if (si()) return r(true);
    const fin = (v: boolean) => { dejar(); clearTimeout(reloj); r(v); };
    const dejar = alCambiar(parte, () => si() && fin(true));
    const reloj = setTimeout(() => fin(false), ms);
  });
}

const campo = () => document.querySelector<HTMLInputElement>("[data-buscador]")!;
const poner = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
function escribir(texto: string) {
  poner.call(campo(), texto);
  campo().dispatchEvent(new InputEvent("input", { bubbles: true }));
}
const tecla = (key: string, mas: KeyboardEventInit = {}) =>
  campo().dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...mas }));

const alDia = () => hasta("busca", () => leer("busca")[0] === escritura());

/** De la tecla a que la ventana de proyección avisa que lo dibujó. */
async function hastaElProyector(key: string, mas?: KeyboardEventInit) {
  const antes = leer("medicion").pintado;
  const t = performance.now();
  tecla(key, mas);
  return (await hasta("medicion", () => leer("medicion").pintado > antes)) ? performance.now() - t : NaN;
}

/** Baja una lista larga de a un pedazo por cuadro; cuadros por segundo. */
async function bajar(caja: Element | undefined) {
  const v: number[] = [];
  if (!caja) return v;
  let antes = await cuadro();
  for (let i = 0; i < 240; i++) {
    caja.scrollTop += 90;
    const t = await cuadro();
    if (Number.isNaN(t - antes)) return [];
    v.push(t - antes);
    antes = t;
  }
  // De a medio segundo: un cuadro suelto no dice nada.
  const tramos: number[] = [];
  for (let i = 0; i + 30 <= v.length; i += 30) tramos.push(30_000 / v.slice(i, i + 30).reduce((a, b) => a + b));
  return tramos;
}
const laMasLarga = (en: string) =>
  [...document.querySelectorAll(`${en}, ${en} *`)].filter((e) => e.scrollHeight > e.clientHeight + 400 && getComputedStyle(e).overflowY !== "visible")
    .sort((a, b) => b.scrollHeight - a.scrollHeight)[0];

export async function medirTodo() {
  const filas: Medido[] = [];
  const anotar = (que: string, unidad: "ms" | "cps", meta: number | null, valores: number[]) =>
    filas.push({ que, unidad, meta, valores: valores.filter(Number.isFinite) });

  // Este archivo puede llegar antes de que el panel esté dibujado.
  while (!campo()) await espera(20);
  // La Biblia y las canciones ya leídas, y el proyector puesto.
  for (let i = 0; i < 60; i++) {
    escribir("");
    escribir("jn316");
    if ((await alDia()) && leer("busca")[1].hallados.length && leer("cantos").canciones.length) break;
    await espera(250);
  }
  await espera(1500);
  const proyectar = async (si: boolean) => {
    if (leer("estado").presentando !== si) haz({ tipo: "presentar" });
    await hasta("estado", () => leer("estado").presentando === si);
    await espera(600);
  };
  await proyectar(true);
  /** Lo que se mide en el panel, con el panel a la vista. */
  const tapado = Number.isNaN(await cuadro());
  const enElPanel = async (que: () => Promise<void>) => {
    if (tapado) await proyectar(false);
    await que();
    if (tapado) await proyectar(true);
  };

  const respuesta: number[] = [];
  const vista: number[] = [];
  await enElPanel(async () => { for (const palabra of ["misericordia", "jn316", "canto 4321", "no se turbe", "porque de tal manera", "1 co 13:4-7", "segunda estrofa"]) {
    for (let i = 1; i <= palabra.length; i++) {
      await espera(23);
      const t = performance.now();
      escribir(palabra.slice(0, i));
      if (!(await alDia())) continue;
      respuesta.push(performance.now() - t);
      vista.push((await aLaVista()) - t);
    }
  } });
  anotar("Letra hasta ver los resultados", "ms", 16, vista);
  anotar("  de eso, buscar", "ms", null, respuesta);

  const enters: number[] = [];
  for (let n = 1; n <= 40; n++) {
    escribir(`sal ${n}:1`);
    await alDia();
    await espera(120);
    enters.push(await hastaElProyector("Enter"));
  }
  anotar("Enter hasta verlo en el proyector", "ms", 50, enters);

  const pasos: number[] = [];
  const fluido: number[] = [];
  const dejar = alCambiar("medicion", () => fluido.push(leer("medicion").ritmo));
  for (let n = 0; n < 30; n++) {
    await espera(160);
    pasos.push(await hastaElProyector("ArrowDown"));
  }
  dejar();
  anotar("Siguiente (↓) hasta verlo", "ms", 50, pasos);
  anotar("Fundidos en el proyector", "cps", 60, fluido.filter((x) => x > 0));

  const negros = async () => {
    const v: number[] = [];
    for (let n = 0; n < 20; n++) {
      await espera(150);
      v.push(await hastaElProyector("F8"));
      await espera(100);
      await hastaElProyector("F8", { shiftKey: true });
    }
    return v;
  };
  anotar("Negro, con un versículo", "ms", 50, await negros());

  const video = leer("programa").flatMap((s) => s.filas).find((f) => f.clase === "video");
  const conVideo: number[] = [];
  const ritmo: number[] = [];
  let empieza: number[] = [];
  if (video) {
    haz({ tipo: "tocarFila", id: video.id });
    await espera(1500);
    empieza = [await hastaElProyector("Enter")];
    await espera(1500);
    // Si no se pudo abrir ya no está en vivo: lo que se vio fue el negro.
    const anda = !!leer("estado").vivo;
    if (!anda) empieza = [];
    const dejar = alCambiar("medicion", () => ritmo.push(leer("medicion").video));
    if (anda) await espera(6000);
    dejar();
    if (anda) conVideo.push(...(await negros()));
  }
  anotar("Enter hasta que arranca un video", "ms", 50, empieza);
  anotar("Negro, con un video corriendo", "ms", 50, conVideo);
  anotar("Cuadros del video que se pierden, de cada 100", "ms", null, ritmo.filter((x) => x >= 0));
  tecla("F8");

  escribir("");
  tecla("F7");
  await espera(400);
  await enElPanel(async () => {
    anotar("Bajar por 5.000 canciones", "cps", 60, await bajar(laMasLarga("main")));
    anotar("Bajar por 500 del programa", "cps", 60, await bajar(laMasLarga("aside")));
  });
  medir({ tipo: "medicion", filas });
}
