// Los PDF, página por página. Se abre una vez y queda a mano mientras se usa.
import type { PDFDocumentProxy } from "pdfjs-dist";
import trabajador from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import { medir, urlDe } from "./nucleo";

const DATOS = import.meta.env.DEV ? "/node_modules/pdfjs-dist/" : "/pdf/";
const abiertos = new Map<string, Promise<PDFDocumentProxy>>();
/** Con más, el que hace más que no se usa se cierra. */
const MAXIMO = 3;

export function abrirPdf(id: string): Promise<PDFDocumentProxy> {
  let doc = abiertos.get(id);
  abiertos.delete(id);
  doc ??= (async () => {
    // Pesa: se carga recién con el primer PDF.
    const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
    pdf.GlobalWorkerOptions.workerSrc = trabajador;
    const r = await fetch(urlDe(id));
    if (!r.ok) throw new Error(`no se pudo leer el PDF (${r.status})`);
    const abierto = await pdf.getDocument({
      data: await r.arrayBuffer(),
      cMapUrl: `${DATOS}cmaps/`,
      standardFontDataUrl: `${DATOS}standard_fonts/`,
      wasmUrl: `${DATOS}wasm/`,
      iccUrl: `${DATOS}iccs/`,
    }).promise;
    medir({ tipo: "paginas", id, cuantas: abierto.numPages });
    return abierto;
  })();
  abiertos.set(id, doc);
  // Uno que falló no queda guardado: puede volver la memoria USB.
  doc.catch(() => abiertos.get(id) === doc && abiertos.delete(id));
  for (const [otro, d] of abiertos) {
    if (abiertos.size <= MAXIMO) break;
    abiertos.delete(otro);
    void d.then((x) => x.loadingTask.destroy()).catch(() => {});
  }
  return doc;
}

/** Dibuja una página lo más grande que entre en `ancho` × `alto`. */
export async function dibujarPagina(id: string, pagina: number, ancho: number, alto: number) {
  const doc = await abrirPdf(id);
  const p = await doc.getPage(Math.min(pagina, doc.numPages - 1) + 1);
  const uno = p.getViewport({ scale: 1 });
  const viewport = p.getViewport({ scale: Math.min(ancho / uno.width, alto / uno.height) });
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(viewport.width);
  canvas.height = Math.round(viewport.height);
  await p.render({ canvas, viewport }).promise;
  return canvas;
}
