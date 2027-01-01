// Usa el programa instalado como un operador: teclado y mouse en el panel, y mira
// lo que llega a la ventana de proyección. Se conecta a WebView2 por su puerto de
// depuración (`probar-windows.ps1` lo abre). No usa nada de las pruebas del núcleo.
//   node empaque/usar.cjs puerto carpeta-de-fotos [segunda|mandar|volvio|reabrio]
const path = require('node:path');
const { chromium } = require('playwright');

const [puerto, fotos, vuelta] = process.argv.slice(2);
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
let mal = 0;
const ok = (que, si, mas = '') => { console.log(si ? 'bien' : 'MAL ', '·', que, si ? '' : mas); if (!si) mal++; };
async function hasta(f, ms = 10000) {
  for (const fin = Date.now() + ms; ;) {
    const v = await Promise.resolve().then(f).catch(() => false);
    if (v || Date.now() > fin) return v;
    await espera(20);
  }
}

(async () => {
  let n;
  const conecto = await hasta(async () => (n = await chromium.connectOverCDP(`http://127.0.0.1:${puerto}`)), 60000);
  if (!conecto) throw new Error('el programa no abrió su ventana en un minuto');
  const pagina = (que) => n.contexts().flatMap((c) => c.pages()).find((p) => que.test(new URL(p.url()).pathname));
  // En la app de verdad el panel es la raíz, sin `index.html`.
  const PANEL = /^\/(index\.html)?$/, PARED = /^\/proyeccion\.html$/;
  await hasta(() => pagina(PANEL) && pagina(PARED), 20000);
  const p = pagina(PANEL);
  const q = pagina(PARED);
  if (!p || !q) throw new Error(`faltan ventanas: ${n.contexts().flatMap((c) => c.pages()).map((x) => x.url())}`);
  p.setDefaultTimeout(8000);
  const errores = [];
  for (const x of [p, q]) x.on('pageerror', (e) => errores.push(e.message));
  const ve = () => q.evaluate(() => {
    const v = [...document.querySelectorAll('video')].find((x) => getComputedStyle(x).visibility !== 'hidden');
    if (v) return `video ${v.paused ? 'quieto' : 'corre'} ${v.currentTime.toFixed(1)}`;
    const r = [...document.querySelectorAll('#raiz span')].map((s) => ({ t: s.textContent, y: s.getBoundingClientRect().y, x: s.getBoundingClientRect().x })).sort((a, b) => a.y - b.y || a.x - b.x);
    return r.map((s) => s.t).join(' ').replace(/\s+/g, ' ').trim() || 'negro';
  });
  const llega = async (que) => !!(await hasta(async () => que.test(await ve()), 6000));
  const tecla = (t) => p.keyboard.press(t);
  const foto = async (x, nombre) => x.screenshot({ path: path.join(fotos, `${nombre}.png`) }).catch((e) => console.log('sin foto', nombre, e.message.split('\n')[0]));
  const escribir = async (t) => { await p.locator('[data-buscador]').click(); await p.keyboard.type(t, { delay: 15 }); };
  await p.locator('[data-buscador]').waitFor();
  await hasta(async () => !/Abriendo/.test(await p.locator('body').innerText()));
  await foto(p, `${vuelta ?? 'primera'}-inicio`);

  if (vuelta === 'segunda') {
    ok('el programa sigue como quedó', await hasta(async () => (await p.locator('[data-titulo="Santo, santo, santo"]').count()) === 1));
    ok('y la pantalla abre en negro', (await ve()) === 'negro', await ve());
    await n.close();
    process.exit(mal ? 1 : 0);
  }

  // Las tres que siguen son para cuando se cae lo que dibuja una página:
  // `probar-windows.ps1` mata los procesos entre una y otra.
  const dice = (que) => hasta(async () => que.test(await p.locator('body').innerText()), 5000);
  const salir = async () => {
    await n.close();
    process.exit(mal ? 1 : 0);
  };
  if (vuelta === 'mandar') {
    if (/Sin proyector/.test(await p.locator('body').innerText())) await tecla('F5');
    await escribir('jn316'); await tecla('Enter');
    ok('un versículo en vivo', await llega(/Juan 3:16/), await ve());
    const mide = () => q.evaluate(() => [innerWidth, innerHeight, screen.width, screen.height]);
    ok('la página mide como la pantalla', await hasta(async () => { const [a, b, c, d] = await mide(); return a === c && b === d; }, 3000), String(await mide()));
    return salir();
  }
  if (vuelta === 'volvio') {
    ok('la proyección vuelve con lo que estaba en vivo', await llega(/Juan 3:16/), await ve());
    ok('el panel lo dice', await dice(/falló y se abrió de nuevo/), await p.locator('body').innerText());
    await tecla('ArrowDown');
    ok('y el panel manda', await llega(/Juan 3:17/), await ve());
    await foto(p, 'volvio-panel'); await foto(q, 'volvio-proyeccion');
    await tecla('F8');
    ok('el negro anda', await llega(/^negro$/), await ve());
    // Con una sola pantalla, deja el panel a la vista para poder cerrarlo.
    await tecla('Escape');
    await espera(500);
    return salir();
  }
  if (vuelta === 'reabrio') {
    ok('el panel dice que se abrió de nuevo', await dice(/Versebeam falló y se abrió de nuevo/), await p.locator('body').innerText());
    ok('y la pantalla está en negro', (await ve()) === 'negro', await ve());
    return salir();
  }

  // Lo que la iglesia tenía en la 0.5.0.
  await p.getByRole('button', { name: 'Canciones', exact: true }).click();
  ok('están las canciones de la versión anterior', await hasta(async () => /Cancion de la 0\.5/.test(await p.locator('main').innerText())), await p.locator('main').innerText());

  ok('al abrir, la iglesia no ve nada', (await ve()) === 'negro', await ve());
  // Sin proyector, F5 usa esta misma pantalla.
  if (/Sin proyector/.test(await p.locator('body').innerText())) await tecla('F5');
  const t0 = Date.now();
  await escribir('jn316'); await tecla('Enter');
  ok('un versículo', await llega(/Porque de tal manera.*Juan 3:16/), await ve());
  console.log(`     escribirlo y verlo: ${Date.now() - t0} ms`);
  await foto(q, 'versiculo');
  await tecla('ArrowDown');
  ok('el que sigue', await llega(/Juan 3:17/), await ve());
  await tecla('F8');
  ok('negro', await llega(/^negro$/), await ve());

  await escribir('h61'); await tecla('Enter');
  ok('un himno con su número', await llega(/Santo.*61\. Santo, santo, santo/), await ve());
  // La música sale de la app por el sistema, como en la iglesia.
  const suena = () => Promise.all([p, q].map((x) => x.evaluate(() => [...document.querySelectorAll('audio')].some((a) => !a.paused && !a.error && a.currentTime > 0.5)))).then((v) => v.some(Boolean));
  ok('y su música suena', await hasta(suena));
  await foto(p, 'himno-panel'); await foto(q, 'himno');
  for (const x of [p, q]) await x.evaluate(() => { const a = document.querySelector('audio'); if (a) a.currentTime = 41.5; });
  ok('la letra pasa con la música', await llega(/En numeroso coro/), await ve());
  await tecla('Control+l'); await tecla('F8');
  ok('el negro lo apaga', await llega(/^negro$/), await ve());
  await p.getByRole('button', { name: 'Parar' }).click();
  ok('Parar la calla', await hasta(async () => !(await suena())));

  await p.getByRole('button', { name: 'Biblia', exact: true }).click();
  await p.getByRole('button', { name: /^Versión: / }).click();
  await p.getByRole('menuitemcheckbox', { name: 'Reina Valera Gómez', exact: true }).click();
  await hasta(async () => /Ahora se lee con la Reina Valera Gómez/.test(await p.locator('body').innerText()));
  await escribir('sal 23 1'); await tecla('Enter');
  ok('otra Biblia', await llega(/Jehová.*Reina Valera Gómez/), await ve());

  // Un MP4 de verdad (H.264 y AAC), de los que se bajan para la semana.
  const programa = p.locator('header').getByRole('button', { name: /^Programa/ });
  if (await programa.count()) await programa.click();
  await p.getByRole('button', { name: /^Material de la semana/ }).click();
  await p.getByRole('dialog').getByRole('button', { name: /^Agregar/ }).click();
  await p.locator('[data-fila]', { hasText: 'Informativo' }).click();
  await espera(1500);
  ok('un video espera sin verse', !/corre/.test(await ve()), await ve());
  await tecla('Enter');
  ok('el MP4 corre', await llega(/video corre [1-9]/), await ve());
  await foto(q, 'video');
  await tecla('F8');
  ok('el negro lo saca', await llega(/^negro$/), await ve());
  await escribir('h61'); await espera(200); await tecla('Control+l'); await espera(300);
  await tecla('Escape'); await tecla('Escape');
  await foto(p, 'panel');
  ok('sin errores en las páginas', !errores.length, errores.join('\n'));
  await espera(1500);
  await n.close();
  console.log(mal ? `MAL: ${mal}` : 'TODO BIEN');
  process.exit(mal ? 1 : 0);
})().catch((e) => { console.error('MAL', e); process.exit(1); });
