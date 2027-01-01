// Nada se corta en las pantallas chicas ni con Windows agrandado al 125 o 150 %:
// 1366×768 al 150 % deja 911×480 para el panel.
const { cuenta } = require('./casa.cjs');
const { recorrer } = require('./capturas.cjs');

const TAMANOS = [[1366, 768], [1024, 768], [1093, 582], [960, 600], [911, 480]];
const DEL_PANEL = ['guia', 'vacio', 'ajustes', 'ajustes-himnario', 'pegar', 'preparado', 'vivo', 'buscar', 'canciones', 'biblia', 'himnos', 'himno', 'video', 'negro', 'teclas', 'celular-panel', 'plataforma-panel'];

/** Los textos que se ven a medias: pasan el borde de lo que los contiene. Lo que
 *  se acorta con «…» está bien, si queda algo para leer. */
function cortados() {
  const mal = [];
  const ver = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = ver.nextNode()); ) {
    const e = n.parentElement;
    const dice = n.data.trim();
    if (!dice || e.closest('[data-monitor],[aria-hidden=true],script,style,.sr-only') || !e.checkVisibility({ visibilityProperty: true, opacityProperty: true })) continue;
    const r = document.createRange(); r.selectNodeContents(n);
    let { left, right, top, bottom } = r.getBoundingClientRect();
    if (right - left < 1) continue;
    for (let a = e; a; a = a.parentElement) {
      const s = getComputedStyle(a); const c = a.getBoundingClientRect();
      if (s.textOverflow === 'ellipsis' && s.overflowX !== 'visible') {
        if (right > c.right + 1 && c.width < 56) mal.push(`«${dice}» queda en ${Math.round(c.width)} px`);
        left = Math.max(left, c.left); right = Math.min(right, c.right);
      }
      if (s.webkitLineClamp !== 'none') { top = Math.max(top, c.top); bottom = Math.min(bottom, c.bottom); }
      const corta = s.overflowX !== 'visible' || a.matches('button,kbd') || a === document.body;
      if (corta && (right > c.right + 1 || left < c.left - 1)) { mal.push(`«${dice}» se sale ${Math.round(Math.max(right - c.right, c.left - left))} px de ${a.tagName.toLowerCase()}.${String(a.className).slice(0, 40)}`); break; }
      if (/auto|scroll/.test(s.overflowY)) { if (bottom < c.top || top > c.bottom) break; top = Math.max(top, c.top); bottom = Math.min(bottom, c.bottom); }
      else if ((s.overflowY !== 'visible' || a === document.body) && top < c.bottom - 1 && bottom - c.bottom > (bottom - top) * 0.25) { mal.push(`«${dice}» se corta abajo en ${a.tagName.toLowerCase()}.${String(a.className).slice(0, 40)}`); break; }
    }
  }
  // Lo que ve la iglesia se tiene que distinguir.
  const vivo = document.querySelector('aside [data-monitor]');
  if (vivo && vivo.clientWidth < 110) mal.push(`lo que ve la iglesia queda en ${vivo.clientWidth} px`);
  // Lo que más se usa está siempre a la vista, sin correr nada.
  const d = document.querySelector('[role=dialog]');
  const ultimo = [...(d ? d.querySelectorAll(':scope > footer button, :scope > form > footer button') : document.querySelectorAll('aside button'))].at(-1);
  if (ultimo && ultimo.getBoundingClientRect().bottom > innerHeight) mal.push(`«${ultimo.innerText}» queda afuera`);
  return [...new Set(mal)];
}

/** La ventana ya tiene ese tamaño, y lo de adentro está quieto hace tres cuadros:
 *  en una máquina cargada, medir antes ve el cuadro de antes. */
async function acomodada([ancho, alto]) {
  const como = () => [innerWidth, innerHeight, ...[...document.querySelectorAll('body, aside, [role=dialog], [role=dialog] *')].map((e) => { const r = e.getBoundingClientRect(); return `${r.y} ${r.height}`; })].join();
  const antes = como();
  for (let i = 0; i < 3; i++) await new Promise((l) => requestAnimationFrame(l));
  return innerWidth === ancho && innerHeight === alto && como() === antes;
}

module.exports = async () => {
  const { ok, fin } = cuenta('tamanos');
  const errores = await recorrer(async (nombre, p) => {
    if (!DEL_PANEL.includes(nombre)) return;
    for (const [width, height] of TAMANOS) {
      await p.setViewportSize({ width, height }); await p.waitForFunction(acomodada, [width, height]);
      const mal = await p.evaluate(cortados);
      ok(`${nombre} a ${width}×${height}`, !mal.length, mal.join('\n  '));
    }
    await p.setViewportSize({ width: 1366, height: 768 }); await p.waitForTimeout(40);
  });
  ok('sin errores en las páginas', !errores.length, errores.join('\n'));
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
