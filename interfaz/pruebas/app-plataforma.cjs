// La pantalla de la plataforma: nunca en la del proyector, y nada de lo que
// dice llega a la iglesia.
const { abrir, cuenta } = require('./casa.cjs');

(async () => {
  const { ok, fin } = cuenta('plataforma');
  const c = await abrir({ pantallas: 'tres' });
  const p = c.panel;
  const d = p.getByRole('dialog');
  const menu = async (n) => { await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: n }).click(); };
  const donde = async () => (await c.hechos()).filter((h) => h.startsWith('plataforma')).at(-1);
  for (const cita of ['juan 3 16', 'salmos 23 1']) { await c.escribir(cita); await c.espera(80); await c.tecla('Control+l', 'Escape'); }

  await menu('Pantalla de la plataforma');
  const lugares = await d.getByRole('radio').allTextContents();
  ok('ofrece la tercera y ninguna otra', lugares.length === 2 && /Pantalla 3/.test(lugares[1]), lugares.join());
  await d.getByRole('radio', { name: /Pantalla 3/ }).click();
  ok('va a esa', await c.hasta(async () => await donde() === 'plataforma Some(3)'), await donde());

  await d.getByRole('button', { name: 'Usar un celular' }).click();
  await d.getByText(/\/plataforma$/).waitFor();
  const dir = `http://${(await d.textContent()).match(/127\.0\.0\.1:\d{4,5}\/plataforma/)[0]}`;
  const pin = (await d.textContent()).match(/PIN\s*(\d{6})/)[1];
  const t = await (await c.navegador.newContext({ viewport: { width: 1280, height: 800 }, locale: 'es-AR' })).newPage();
  const errores = [];
  t.on('pageerror', (e) => errores.push(e.message));
  await t.goto(dir);
  await t.locator('#pin').fill(pin);
  await t.getByText('El proyector está en negro').waitFor();
  const dice = () => t.evaluate(() => document.body.innerText.replace(/\s+/g, ' '));
  await ok('dice la hora', async () => /\d{1,2}:\d{2}/.test(await t.locator('time').textContent()));

  const campo = d.getByRole('textbox', { name: 'Mensaje' });
  await campo.fill('Acercá el micrófono');
  await c.tecla('Enter');
  await t.getByText('Acercá el micrófono').waitFor();
  await d.getByRole('button', { name: '30 min' }).click();
  await t.getByText(/^Le quedan (30:00|29:5\d)/).waitFor();
  if (process.env.FOTO) await p.screenshot({ path: `${process.env.FOTO}-panel.png` });
  ok('nada de eso llega a la iglesia', await c.ve() === 'negro');
  await d.getByRole('button', { name: 'Cerrar' }).click();

  await c.escribir('juan 3 16');
  await c.tecla('Enter');
  ok('la iglesia ve lo mandado y nada más', await c.llega(/de tal manera/) && !/micrófono|quedan/.test(await c.ve()), await c.ve());
  await t.getByText('de tal manera').first().waitFor();
  ok('muestra lo que ve la iglesia y lo que sigue', /Sigue/.test(await dice()) && /Juan 3:16/.test(await dice()), await dice());
  const sale = await t.evaluate(() => document.documentElement.scrollHeight > innerHeight || document.documentElement.scrollWidth > innerWidth);
  ok('entra en la pantalla', !sale);
  if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-tablet.png` });
  for (const [w, h] of [[1024, 768], [1920, 1080], [800, 1280]]) {
    await t.setViewportSize({ width: w, height: h });
    await ok(`entra en ${w}×${h}`, () => t.evaluate(() => [...document.querySelectorAll('time,[data-monitor],[role=alert]')].every((e) => { const r = e.getBoundingClientRect(); return r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight; })));
    if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-${w}.png` });
  }

  // Un momento con el nombre largo no tapa a quién le toca ni por cuánto.
  await p.locator('[data-seccion]').first().getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: /^Momento/ }).click();
  await d.getByLabel('Qué es').fill('Oración por los enfermos y por las familias de la iglesia');
  await d.getByLabel('Quién lo hace').fill('Hermana María de los Ángeles Fernández');
  await d.getByLabel('Minutos').fill('15');
  await c.tecla('Enter');
  await p.locator('[data-fila]', { hasText: 'enfermos' }).click();
  await t.getByText('15 min').waitFor();
  for (const [w, h] of [[1024, 768], [1280, 720], [1920, 1080], [800, 1280]]) {
    await t.setViewportSize({ width: w, height: h });
    await ok(`con un nombre largo se lee quién y cuánto en ${w}×${h}`, () => t.evaluate(() => {
      const x = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      while (!/15 min/.test(x.nextNode().data));
      const r = document.createRange(); r.selectNodeContents(x.currentNode);
      const { bottom, height } = [...r.getClientRects()].at(-1);
      // Un renglón es más alto que su lugar: cuenta si se ve al menos la mitad.
      const fin = bottom - height / 2;
      for (let a = x.currentNode.parentElement; a; a = a.parentElement) if (getComputedStyle(a).overflowY !== 'visible' && fin > a.getBoundingClientRect().bottom) return false;
      return fin <= innerHeight;
    }));
    if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-largo-${w}.png` });
  }

  // Con otro momento largo después y un mensaje, el mensaje no tapa a quién le sigue.
  await p.locator('[data-seccion]').first().getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: /^Momento/ }).click();
  await d.getByLabel('Qué es').fill('Testimonios de agradecimiento de las familias nuevas');
  await d.getByLabel('Quién lo hace').fill('Hermano Juan Sebastián Rodríguez Domínguez');
  await c.tecla('Enter');
  await t.getByText(/^Hermano Juan/).waitFor();
  ok('sigue el mensaje', await t.getByRole('alert').isVisible() && /En vivo/.test(await dice()), await dice());
  for (const [w, h] of [[1024, 768], [1280, 720], [1920, 1080], [800, 1280]]) {
    await t.setViewportSize({ width: w, height: h });
    await ok(`el mensaje no tapa lo que sigue en ${w}×${h}`, () => t.evaluate(() => document.querySelector('[data-monitor]').nextElementSibling.getBoundingClientRect().bottom <= document.querySelector('[role=alert]').getBoundingClientRect().top));
    if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-mensaje-${w}.png` });
  }

  // Con un himno en vivo hay un dato más, y también entra.
  await menu('Pantalla de la plataforma');
  await d.getByRole('button', { name: 'Quitar' }).first().click();
  await t.getByRole('alert').waitFor({ state: 'detached' });
  await d.getByRole('button', { name: 'Cerrar' }).click();
  await c.escribir('h61');
  await c.espera(150);
  await c.tecla('Enter');
  await c.llega(/Santo/);
  await p.locator('[data-fila]', { hasText: 'enfermos' }).click();
  await ok('dice qué momento va y qué estrofa viene', async () => /Ahora Oración.*Después/.test(await dice()), dice);
  for (const [w, h] of [[1024, 768], [1280, 720], [1920, 1080]]) {
    await t.setViewportSize({ width: w, height: h });
    await ok(`con un himno en vivo entra todo en ${w}×${h}`, () => t.evaluate(() => document.querySelector('[data-monitor]').nextElementSibling.getBoundingClientRect().bottom <= innerHeight));
    if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-himno-${w}.png` });
  }
  await c.escribir('juan 3 16');
  await c.espera(150);
  await c.tecla('Enter');
  await c.llega(/de tal manera/);

  // Se va el monitor: la ventana se cierra y el proyector sigue.
  await c.pantallas('dos');
  await p.getByText('La pantalla de la plataforma se cerró').waitFor();
  await ok('se cierra sola', async () => await donde() === 'plataforma None', async () => await donde());
  ok('la iglesia sigue viendo lo mismo', await c.llega(/de tal manera/));
  ok('sin errores', !errores.length && !c.errores.length, [...errores, ...c.errores].join('\n'));
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error('plataforma:', e); process.exit(1); });
