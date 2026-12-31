// Todo lo que se lee tiene 7 a 1 contra lo que tiene detrás, en todas las
// pantallas. Lo apagado no cuenta: que se vea menos es el mensaje.
const { cuenta } = require('./casa.cjs');
const { recorrer } = require('./capturas.cjs');

/** Corre adentro de la página: los textos que no llegan. */
const flojos = () => {
  const lienzo = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const color = (c) => { lienzo.clearRect(0, 0, 1, 1); lienzo.fillStyle = c; lienzo.fillRect(0, 0, 1, 1); const [r, g, b, a] = lienzo.getImageData(0, 0, 1, 1).data; return [r, g, b, a / 255]; };
  const encima = (a, b) => [0, 1, 2].map((i) => a[i] * a[3] + b[i] * (1 - a[3])).concat(1);
  const luz = (c) => { const [r, g, b] = c.map((x) => { const v = x / 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const mal = new Map();
  let vistos = 0;
  // Con un cuadro abierto, lo de atrás está apagado a propósito.
  const cuadros = document.querySelectorAll('[role=dialog]');
  const raiz = cuadros.length ? cuadros[cuadros.length - 1] : document.body;
  const mide = (el, texto, letra) => {
    let opaco = 1;
    const capas = [];
    for (let e = el; e; e = e.parentElement) {
      const s = getComputedStyle(e);
      if (s.visibility === 'hidden' || e.matches('[disabled],[aria-disabled=true],[data-disabled],[data-muestra],.sr-only')) return;
      opaco *= Number(s.opacity);
      capas.push(color(s.backgroundColor));
    }
    const fondo = capas.reverse().reduce((abajo, c) => encima(c, abajo), [11, 11, 13, 1]);
    const c = color(letra);
    const [a, b] = [luz(encima([c[0], c[1], c[2], c[3] * opaco], fondo)), luz(fondo)].sort((x, y) => y - x);
    const da = (a + 0.05) / (b + 0.05);
    vistos++;
    if (da < 6.95) mal.set(`${da.toFixed(1)} «${texto.trim().slice(0, 40)}» ${letra} sobre ${fondo.slice(0, 3).map(Math.round)}`, 1);
  };
  const nodos = document.createTreeWalker(raiz, NodeFilter.SHOW_TEXT);
  while (nodos.nextNode()) {
    const n = nodos.currentNode;
    const el = n.parentElement;
    if (!n.textContent.trim() || el.closest('style,script,svg')) continue;
    const r = el.getBoundingClientRect();
    if (r.width && r.height) mide(el, n.textContent, getComputedStyle(el).color);
  }
  for (const e of raiz.querySelectorAll('input[placeholder],textarea[placeholder]')) if (!e.value) mide(e, e.placeholder, getComputedStyle(e, '::placeholder').color);
  return { vistos, mal: [...mal.keys()] };
};

(async () => {
  const { ok, fin } = cuenta('contraste');
  const errores = await recorrer(async (n, pag) => {
    // Lo que ve la iglesia lo mide el núcleo, sobre la imagen (prueba `laminas`).
    if (n === 'proyeccion') return;
    // Un color a mitad de camino no es el que queda.
    await pag.evaluate(() => Promise.allSettled(document.getAnimations().filter((a) => a.effect?.getComputedTiming().endTime !== Infinity).map((a) => a.finished)));
    const { vistos, mal } = await pag.evaluate(flojos);
    ok(`${n}: se lee`, vistos > 0 && !mal.length, `\n   ${mal.join('\n   ')}`);
  });
  ok('sin errores', !errores.length, errores.join(' | '));
  process.exit(fin() ? 1 : 0);
})();
