// Se cae el proceso que dibuja una página, como cuando falta memoria. En el
// programa avisa WebView2 y la recarga Tauri; acá se hacen esas dos cosas a mano.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('caida');
  const m = await medios();
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, espera } = c;
  let q = c.proyeccion;
  const caer = async (para, pagina) => {
    const cdp = await pagina.context().newCDPSession(pagina);
    cdp.send('Page.crash').catch(() => {});
    await pagina.waitForEvent('crash');
    await fetch(`${c.url}/prueba/caer/${para}`, { method: 'POST' });
    return c.nueva(para === 'panel' ? 'index.html' : 'proyeccion.html', para === 'panel' ? undefined : { width: 960, height: 540 });
  };
  const texto = () => q.locator('#raiz').innerText().then((t) => t.replace(/\s+/g, ' '));
  const video = () => q.evaluate(() => { const v = [...document.querySelectorAll('video')].find((x) => getComputedStyle(x).visibility !== 'hidden'); return v ? { t: v.currentTime, corre: !v.paused } : null; });

  await c.elegira(m.video);
  await p.locator('[data-seccion]').nth(1).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: 'Video, audio, imagen o PDF' }).click();
  await p.locator('[data-fila]').first().click(); await espera(550);
  await tecla('Enter');
  ok('el video corre', await llega('video corre'));
  await ok('y avanza', async () => (await video())?.t > 1.5);
  q = await caer('proyeccion', q);
  await ok('sigue por donde iba', async () => { const v = await video(); return v?.corre && v.t > 1.2; }, async () => JSON.stringify(await video()));
  await ok('el panel lo dice', async () => /La pantalla del proyector falló/.test(await p.getByRole('alert').first().innerText()));

  await escribir('jn316'); await espera(100); await tecla('Enter');
  await ok('lo que se manda llega a la página nueva', async () => /Juan 3:16/.test(await texto()), texto);
  // Con un cuadro abierto, que se va con la página: el teclado no queda trabado.
  await tecla('F1');
  await p.getByRole('dialog').waitFor();
  const otro = await caer('panel', p);
  await otro.locator('[data-buscador]').waitFor({ timeout: 15000 });
  await ok('el panel vuelve y lo dice', async () => /El panel falló/.test(await otro.locator('body').innerText()));
  ok('el proyector no cambió', /Juan 3:16/.test(await texto()), await texto());
  await otro.locator('[data-buscador]').click();
  await otro.keyboard.type('sal231'); await espera(150); await otro.keyboard.press('Enter');
  await ok('y manda', async () => /Salmos 23:1/.test(await texto()), texto);

  q = await caer('proyeccion', q);
  await espera(400);
  ok('dos caídas seguidas: negro', (await texto()).trim() === '', await texto());
  ok('sin errores', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};

if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
