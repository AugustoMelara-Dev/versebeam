// El celular de verdad contra el servidor de verdad: entra con su PIN, manda
// solo manteniendo apretado, y cortarle la red no cambia lo que ve la iglesia.
const { devices } = require('playwright');
const { abrir, cuenta, wifi } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

(async () => {
  const m = await medios();
  const { ok, fin } = cuenta('celular');
  const c = await abrir({ pantallas: 'tres' });
  const p = c.panel;
  const d = p.getByRole('dialog');
  const agregar = async (cita) => { await c.escribir(cita); await c.espera(80); await c.tecla('Control+l'); await c.espera(80); await c.tecla('Escape'); };
  await agregar('juan 3 16');
  await agregar('salmos 23 1');
  await c.elegira(m.video);
  await p.getByRole('button', { name: 'Agregar' }).first().click();
  await p.getByRole('menuitem', { name: /Video, audio/ }).click();
  await p.locator('[data-fila]').nth(2).waitFor();

  // Apagado hasta que se enciende.
  await p.getByRole('button', { name: 'Menú' }).click();
  await p.getByRole('menuitem', { name: 'Celular' }).click();
  ok('empieza apagado', !(await d.locator('[data-pin]').count()));
  await d.getByRole('switch').click();
  await d.locator('[data-pin]').waitFor();
  const pinDe = () => d.locator('[data-pin]').textContent();
  const dir = `http://${(await d.textContent()).match(/127\.0\.0\.1:\d{4,5}/)[0]}`;
  ok('el PIN son seis números', /^\d{6}$/.test(await pinDe()), await pinDe());
  ok('hay un QR', await d.getByRole('img', { name: 'QR' }).count() === 1);
  if (process.env.FOTO) await p.screenshot({ path: `${process.env.FOTO}-panel.png` });

  // Sin PIN no se ve ni se manda nada.
  const cabezas = { Origin: dir, 'Content-Type': 'application/json' };
  const manda = (o, h = {}) => fetch(`${dir}/orden`, { method: 'POST', headers: { ...cabezas, ...h }, body: JSON.stringify(o) }).then((r) => r.status);
  for (const r of ['eventos/celular', 'eventos/plataforma', 'buscar?q=juan', 'medio/x']) ok(`sin PIN no da ${r}`, (await fetch(`${dir}/${r}`)).status === 401);
  ok('sin PIN no manda', await manda({ cuando: 0, orden: { tipo: 'negro' } }) === 401);
  ok('otra página no manda', await manda({}, { Origin: 'http://otra.example' }) === 403);
  ok('sin decir de dónde viene, tampoco', (await fetch(`${dir}/entrar`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{"pin":"1"}' })).status === 403);
  ok('el panel no se da afuera', (await fetch(`${dir}/index.html`)).status === 404 && (await fetch(`${dir}/ordenar/0/0`, { method: 'POST', headers: cabezas, body: '{"tipo":"enter"}' })).status === 404);
  ok('no sale de la carpeta', (await fetch(`${dir}/assets/..%2f..%2fpackage.json`)).status === 404);

  const aire = await wifi();
  const quien = await c.navegador.newContext({ ...devices['iPhone 13'], locale: 'es-AR', proxy: aire.proxy });
  quien.setDefaultTimeout(4000);
  const t = await quien.newPage();
  const errores = [];
  t.on('pageerror', (e) => errores.push(e.message));
  await t.goto(dir);
  await t.locator('#pin').fill('000000' === await pinDe() ? '111111' : '000000');
  await t.getByText('Ese no es el PIN.').waitFor();
  if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-pin.png` });
  await t.locator('#pin').fill(await pinDe());
  const boton = (n) => t.getByRole('button', { name: n, exact: true });
  const fila = (n) => t.locator('section button', { hasText: n }).first();
  await fila('Juan 3:16').waitFor();
  await p.getByText('1 conectado').waitFor();
  ok('el panel dice que hay uno', true);
  await c.tecla('Escape');

  // Un toque no manda; apretar un momento, sí.
  const apretar = async (l, ms) => {
    await l.scrollIntoViewIfNeeded();
    const b = await l.boundingBox();
    await t.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
    await t.mouse.down();
    await c.espera(ms);
    await t.mouse.up();
  };
  await apretar(fila('Juan 3:16'), 250);
  await c.espera(500);
  ok('un toque corto no manda', await c.ve() === 'negro');
  await apretar(fila('Juan 3:16'), 800);
  ok('apretado, manda', await c.llega(/de tal manera/), await c.ve());
  await p.getByText('Desde el celular: Juan 3:16').waitFor();
  ok('el panel dice quién fue', true);
  await t.getByText('En vivo').first().waitFor();
  if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-control.png` });

  // Lo que el operador tenía listo sigue siendo suyo.
  await c.escribir('genesis 1 1');
  await p.getByText('En el principio').first().waitFor();
  await apretar(fila('Salmos 23:1'), 800);
  ok('manda otra', await c.llega(/pastor/), await c.ve());
  ok('lo escrito en el panel sigue ahí', await p.locator('[data-buscador]').inputValue() === 'genesis 1 1');
  await c.tecla('Enter');
  ok('el Enter del operador manda lo suyo', await c.llega(/En el principio/), await c.ve());

  await boton('Siguiente').tap();
  ok('pasa al siguiente', await c.llega(/desordenada/), await c.ve());
  // Un toque de más, o en el bolsillo, no vuelve a mostrar lo que se sacó.
  const donde = await boton('Negro').boundingBox();
  const tocarAhi = () => t.touchscreen.tap(donde.x + donde.width / 2, donde.y + donde.height / 2);
  for (const espera of [0, 250, 600]) { await tocarAhi(); await c.espera(espera); }
  ok('negro', await c.llega('negro'));
  await c.espera(400);
  ok('tocar Negro de más deja el negro', await c.ve() === 'negro', await c.ve());
  const volver = boton('Volver: mantené apretado');
  await volver.tap();
  await c.espera(500);
  ok('volver con un toque no muestra nada', await c.ve() === 'negro', await c.ve());
  await ok('la fila dice que está en negro', async () => await fila('Salmos 23:1').or(t.locator('button', { hasText: 'En negro' })).first().isVisible() && !(await t.getByText('En vivo').count()));
  if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-negro.png` });
  await apretar(volver, 800);
  ok('vuelve', await c.llega(/desordenada/), await c.ve());

  // Buscar.
  await t.getByRole('textbox', { name: 'Buscar' }).fill('juan 11 35');
  const hallado = t.locator('button', { hasText: 'Juan 11:35' }).first();
  await hallado.waitFor();
  ok('buscar no cambia nada', /desordenada/.test(await c.ve()));
  await apretar(hallado, 800);
  ok('manda lo que encontró', await c.llega(/lloró/), await c.ve());
  await t.getByRole('button', { name: 'Borrar lo escrito' }).tap();

  // Un video no viaja al celular; se maneja igual.
  await apretar(fila('Informativo'), 800);
  ok('el video sale', await c.llega('video corre', 5000), await c.ve());
  await boton('Pausar').tap();
  ok('pausa', await c.llega('video quieto'), await c.ve());
  ok('el video no baja al celular', !(await t.locator('video').count()));

  // Un audio largado desde el celular se calla desde ahí.
  await c.elegira(m.audio);
  await c.tecla('Escape');
  if (await p.getByRole('dialog').count()) await c.tecla('Escape');
  await p.getByRole('button', { name: 'Agregar' }).first().click();
  await p.getByRole('menuitem', { name: /Video, audio/ }).click();
  await fila('Llamado').waitFor();
  await apretar(fila('Llamado'), 800);
  await boton('Parar la música').waitFor();
  if (process.env.FOTO) await t.screenshot({ path: `${process.env.FOTO}-musica.png` });
  await boton('Parar la música').tap();
  await p.getByRole('group', { name: 'Música' }).waitFor({ state: 'detached' });
  ok('para la música que largó', true);

  // Órdenes viejas o sobre otra cosa.
  const deAdentro = (o) => t.evaluate((x) => fetch('/orden', { method: 'POST', body: JSON.stringify(x) }).then(async (r) => [r.status, await r.text()]), o);
  await apretar(fila('Juan 3:16'), 800);
  await c.llega(/de tal manera/);
  const tarde = await deAdentro({ cuando: 1, orden: { tipo: 'negro' } });
  ok('una orden vieja no se cumple', tarde[0] === 409 && /tarde/.test(tarde[1]) && /de tal manera/.test(await c.ve()), JSON.stringify(tarde));

  // La orden llega y la respuesta se pierde: no dice que el proyector sigue igual.
  await t.route('**/orden', async (r) => {
    const q = r.request();
    const { 'content-length': _, ...h } = await q.allHeaders();
    await fetch(q.url(), { method: 'POST', headers: h, body: q.postData() });
    await r.abort();
  });
  await boton('Negro').tap();
  ok('el negro sale aunque se pierda la respuesta', await c.llega('negro'));
  await ok('y el celular no dice que nada cambió', async () => await t.getByText('No llegó la respuesta').isVisible() && !(await t.getByText('sigue igual').count()), () => t.locator('body').innerText());
  await t.unroute('**/orden');
  await apretar(volver, 800);
  await c.llega(/de tal manera/);

  // Se corta la red: la iglesia ve lo mismo y el celular lo dice.
  aire.cortar();
  await t.getByText('Sin conexión. El proyector sigue igual.').waitFor({ timeout: 9000 });
  ok('sin red el proyector sigue igual', /de tal manera/.test(await c.ve()));
  await apretar(fila('Salmos 23:1'), 800);
  aire.volver();
  await t.getByText('Sin conexión').waitFor({ state: 'detached', timeout: 12000 });
  await c.espera(400);
  ok('lo apretado sin red no sale después', /de tal manera/.test(await c.ve()), await c.ve());

  // Echar a todos cambia el PIN.
  await p.getByRole('button', { name: /^Celular: 1 conectado/ }).click();
  const antes = await pinDe();
  await d.getByRole('button', { name: 'Desconectar a todos' }).click();
  await t.locator('#pin').waitFor({ timeout: 9000 });
  await p.waitForFunction((x) => document.querySelector('[data-pin]').textContent !== x, antes);
  ok('afuera, y con otro PIN', true);
  for (let i = 0; i < 5; i++) await fetch(`${dir}/entrar`, { method: 'POST', headers: cabezas, body: JSON.stringify({ pin: 'no' }) });
  ok('con cinco errores hay que esperar', (await fetch(`${dir}/entrar`, { method: 'POST', headers: cabezas, body: JSON.stringify({ pin: await pinDe() }) })).status === 429);
  await d.getByText('Alguien probó muchos PIN').waitFor();
  await d.getByRole('switch').click();
  const callado = () => fetch(dir).then(() => false, () => true);
  await ok('apagado, no contesta', callado);
  await c.espera(300);
  ok('y sigue apagado', await callado());
  ok('el proyector no se movió', /de tal manera/.test(await c.ve()));
  ok('sin errores', !errores.length && !c.errores.length, [...errores, ...c.errores].join('\n'));
  aire.cerrar();
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error('celular:', e); process.exit(1); });
