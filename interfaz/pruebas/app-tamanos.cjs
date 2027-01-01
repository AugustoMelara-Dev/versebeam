// Nada se corta en las pantallas chicas ni con Windows agrandado al 125 o 150 %:
// 1366×768 al 150 % deja 911×480 para el panel.
const { abrir, cuenta } = require('./casa.cjs');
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
  for (const b of document.querySelectorAll('[data-monitor] button')) {
    const [r, m] = [b.getBoundingClientRect(), b.closest('[data-monitor]').getBoundingClientRect()];
    if (b.checkVisibility() && (r.left < m.left || r.right > m.right)) mal.push(`«${b.innerText}» no entra en el monitor: ${Math.round(r.width)} de ${Math.round(m.width)} px`);
  }
  // Lo que más se usa está siempre a la vista, sin correr nada.
  const d = document.querySelector('[role=dialog]');
  const ultimo = [...(d ? d.querySelectorAll(':scope > footer button, :scope > form > footer button') : document.querySelectorAll('aside button'))].at(-1);
  if (ultimo && ultimo.getBoundingClientRect().bottom > innerHeight) mal.push(`«${ultimo.innerText}» queda afuera`);
  return [...new Set(mal)];
}

/** La ventana ya tiene ese tamaño, y lo de adentro está quieto hace tres cuadros:
 *  en una máquina cargada, medir antes ve el cuadro de antes. */
const acomodada = (p, { width, height }) => p.evaluate(async ([ancho, alto]) => {
  const como = () => [innerWidth, innerHeight, ...[...document.querySelectorAll('body, aside, [role=dialog], [role=dialog] *')].map((e) => { const r = e.getBoundingClientRect(); return `${r.y} ${r.height}`; })].join();
  // La vuelta va acá adentro: `waitForFunction` no repite lo que contesta después.
  for (let vez = 0; vez < 200; vez++) {
    const antes = como();
    for (let i = 0; i < 3; i++) await new Promise((l) => requestAnimationFrame(l));
    if (innerWidth === ancho && innerHeight === alto && como() === antes) return;
  }
  throw new Error(`no se acomodó a ${ancho}×${alto}`);
}, [width, height]);

/** Lo que tiene que leerse entero: cuánto le falta. A lo alto cuenta un renglón,
 *  no la cola de una letra. */
const falta = (e) => Math.max(e.scrollWidth - e.clientWidth, e.scrollHeight - e.clientHeight > 8 ? e.scrollHeight - e.clientHeight : 0);

/** El programa con momentos y lecturas por turnos, y un capítulo con dos versiones. */
async function conMomentos(ok) {
  const c = await abrir();
  const { panel: p, tecla, escribir, espera } = c;
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const enCada = async (que, mirar) => {
    for (const [width, height] of [...TAMANOS, [1920, 1080]]) {
      await p.setViewportSize({ width, height }); await acomodada(p, { width, height });
      if (process.env.FOTO) await p.screenshot({ path: `${process.env.FOTO}-${que.replace(/ /g, '-')}-${width}.png` });
      const mal = [...await p.evaluate(cortados), ...await mirar()].filter(Boolean);
      ok(`${que} a ${width}×${height}`, !mal.length, mal.join('\n  '));
    }
    await p.setViewportSize({ width: 1366, height: 768 }); await espera(40);
  };
  const entero = async (l, que) => { const n = await l.evaluate(falta); return n > 0 && `a «${que}» le faltan ${n} px`; };

  const plantilla = p.locator('aside').getByRole('button', { name: 'Empezar con una plantilla' });
  await enCada('el programa vacío', async () => [await entero(plantilla.locator('span'), 'Empezar con una plantilla')]);
  await plantilla.click();
  await p.getByRole('dialog').getByRole('button', { name: /^Culto breve/ }).click();

  // Con un momento en curso se lee cuál es y qué sigue, también con el mouse en la fila.
  await fila('Anuncios').click();
  const caja = p.locator('aside .border-dashed');
  await caja.getByText('Himno por elegir').waitFor();
  await enCada('un momento en curso', async () => {
    await fila('Anuncios').hover();
    return [await entero(fila('Anuncios').locator('.truncate'), 'Anuncios'), ...await Promise.all([0, 1].map((i) => entero(caja.locator('p').nth(i), i ? 'Sigue' : 'Ahora')))];
  });

  // La marca de por turnos no depende de lo largo de la cita.
  await escribir('1 tesalonicenses 5 16-24'); await espera(150); await tecla('Control+l', 'Escape');
  await fila('Tesalonicenses').hover();
  await fila('Tesalonicenses').getByRole('button', { name: 'Leer por turnos' }).click();
  await p.mouse.move(700, 5);
  await enCada('una lectura por turnos', async () => {
    await fila('Tesalonicenses').scrollIntoViewIfNeeded();
    return [await fila('Tesalonicenses').evaluate((f) => {
      const m = f.querySelector('.lucide-users-round:not(button *)');
      const [r, a] = [m?.getBoundingClientRect(), f.getBoundingClientRect()];
      return !(r?.width >= 14 && r.right <= a.right && !m.closest('.truncate')) && 'no se ve que es por turnos';
    })];
  });

  await escribir('ester 8 9'); await espera(150); await tecla('Enter'); await c.llega(/Ester 8/);
  await p.getByRole('button', { name: 'Otra versión al lado' }).click();
  await p.getByRole('menuitemcheckbox', { name: /King James/ }).click();
  await enCada('un capítulo con dos versiones', async () => [await entero(p.locator('h1 .truncate'), 'Ester 8')]);

  await tecla('F8');
  await p.getByRole('button', { name: 'Volver' }).waitFor();
  await enCada('en negro', async () => []);

  // Si no sale nada al proyector, se lee entero qué pasó y qué hacer.
  const seLee = (textos) => Promise.all(textos.map(async (x) => {
    const e = p.locator('aside [role=alert] p:visible', { hasText: x });
    if (!await e.count()) return `no dice «${x}»`;
    return await e.evaluate((n) => {
      const [r, a] = [n.getBoundingClientRect(), n.closest('[role=alert]').getBoundingClientRect()];
      return r.top < a.top || r.bottom > a.bottom || n.scrollHeight > n.clientHeight + 8;
    }) && `«${x}» no se lee entero`;
  }));
  await c.pantallas('una');
  await p.getByText('Se cortó el proyector').waitFor();
  await enCada('el proyector desconectado', () => seLee(['Se cortó el proyector', 'Revisá el cable. Al volver']));
  await c.pantallas('dos');
  await p.getByText('Se cortó el proyector').waitFor({ state: 'detached' });
  await tecla('F5');
  await p.getByText('La proyección está cerrada').waitFor();
  await enCada('la proyección cerrada', () => seLee(['La proyección está cerrada', 'La iglesia no ve nada']));
  await c.pantallas('duplicadas');
  await p.getByText('La iglesia vería este panel').first().waitFor();
  await enCada('las pantallas duplicadas', () => seLee(['La iglesia vería este panel']));
  await c.cerrar();
  return c.errores;
}

/** En inglés: los nombres de las hojas de Ajustes entran en su botón. */
async function enIngles(ok) {
  const c = await abrir();
  const p = c.panel;
  await p.addInitScript(() => { const leer = JSON.parse; JSON.parse = (s, ...r) => leer(typeof s === 'string' ? s.replace(/"idioma":"es"/g, '"idioma":"en"') : s, ...r); });
  await p.reload();
  await p.getByRole('button', { name: 'Menu', exact: true }).click();
  await p.getByRole('menuitem', { name: 'Settings' }).click();
  const hojas = p.getByRole('dialog').locator('nav button');
  await hojas.nth(1).waitFor();
  for (const [width, height] of TAMANOS) {
    await p.setViewportSize({ width, height }); await acomodada(p, { width, height });
    const mal = await hojas.evaluateAll((bs) => bs.filter((b) => {
      const r = document.createRange(); r.selectNodeContents(b);
      const [x, y] = [r.getBoundingClientRect(), b.getBoundingClientRect()];
      return x.top < y.top + 2 || x.bottom > y.bottom - 2 || x.right > y.right;
    }).map((b) => b.innerText));
    ok(`Ajustes en inglés a ${width}×${height}`, !mal.length, mal.join());
  }
  await c.cerrar();
  return c.errores;
}

/** Al achicar la ventana, el cuadro abierto entra enseguida: se encogía de a poco
 *  y lo de abajo quedaba afuera mientras tanto. */
async function seAcomodaDeUna(ok) {
  const c = await abrir();
  const p = c.panel;
  await p.getByRole('button', { name: 'Menú', exact: true }).click();
  await p.getByRole('menuitem', { name: 'Ajustes' }).click();
  await p.getByRole('dialog').waitFor(); await c.espera(300);
  await p.evaluate(() => {
    window.afuera = 0;
    const mirar = () => {
      window.afuera = Math.max(window.afuera, Math.round(document.querySelector('[role=dialog]').getBoundingClientRect().bottom - innerHeight));
      requestAnimationFrame(mirar);
    };
    mirar();
  });
  for (const [width, height] of [...TAMANOS, TAMANOS[0], TAMANOS.at(-1)]) { await p.setViewportSize({ width, height }); await c.espera(200); }
  const afuera = await p.evaluate(() => window.afuera);
  ok('Ajustes no queda afuera al achicar la ventana', afuera <= 0, `${afuera} px`);
  await c.cerrar();
  return c.errores;
}

module.exports = async () => {
  const { ok, fin } = cuenta('tamanos');
  const errores = await recorrer(async (nombre, p) => {
    if (!DEL_PANEL.includes(nombre)) return;
    for (const [width, height] of TAMANOS) {
      await p.setViewportSize({ width, height }); await acomodada(p, { width, height });
      const mal = await p.evaluate(cortados);
      ok(`${nombre} a ${width}×${height}`, !mal.length, mal.join('\n  '));
    }
    await p.setViewportSize({ width: 1366, height: 768 }); await p.waitForTimeout(40);
  });
  errores.push(...await conMomentos(ok));
  errores.push(...await enIngles(ok));
  errores.push(...await seAcomodaDeUna(ok));
  ok('sin errores en las páginas', !errores.length, errores.join('\n'));
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
