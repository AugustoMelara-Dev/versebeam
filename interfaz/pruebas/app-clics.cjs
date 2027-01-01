// Dos clics mandan lo que eligió el primero, una sola vez, aunque la lista se
// corra o cambie debajo del mouse. Los dos clics se dan en el mismo lugar y con
// la pausa de una mano: los de Playwright, pegados, no encuentran nada de esto.
const { abrir, cuenta } = require('./casa.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('clics');
  let c = await abrir();
  let { panel: p, tecla, escribir, llega, ve, espera } = c;
  const hoja = (n) => p.locator('nav').getByRole('button', { name: n, exact: true }).click();
  // Lo que se pidió: mandar más de una vez también es una falla.
  let pedidas = [];
  const anotar = () => p.on('request', (r) => r.url().includes('/ordenar/') && pedidas.push(JSON.parse(r.postData())));
  anotar();
  const mandadas = () => pedidas.filter((o) => ['mandar', 'ya', 'enter', 'enterEnFila'].includes(o.tipo)).length;
  const limpio = async () => { await tecla('F8'); await llega('negro'); await c.hasta(() => pedidas.at(-1)?.tipo === 'apagar'); await espera(60); pedidas = []; };

  /** Clics seguidos sin mover el mouse, como los cuenta Windows. `x`: dónde, de 0 a 1. */
  const clics = async (loc, { ms = 150, n = 2, x = 0.4 } = {}) => {
    const b = await loc.boundingBox();
    await p.mouse.move(b.x + b.width * x, b.y + Math.min(b.height / 2, 20));
    for (let k = 1; k <= n; k++) {
      await p.mouse.down({ clickCount: k }); await p.mouse.up({ clickCount: k });
      if (k < n) await c.pausa(ms);
    }
    await espera(250);
  };
  const salio = async (que, esperado) => ok(que, (await llega(esperado)) && mandadas() === 1, `${await ve()} · ${JSON.stringify(pedidas)}`);

  // Himnos: el primer clic abre la letra, y el segundo cae sobre ella.
  for (const musica of [false, true]) {
    await hoja('Himnos'); await p.getByRole('radio', { name: musica ? 'Con música' : 'Solo letra' }).first().click();
    for (const k of [0, 2, 5, 9]) {
      await hoja('Himnos'); await espera(120); await limpio();
      const f = p.locator('[data-himno]').nth(k);
      const n = await f.getAttribute('data-himno');
      // Con el botón de esa fila, para comparar.
      await f.hover(); await f.getByRole('button', { name: /^Proyectar/ }).click();
      await llega(new RegExp(` ${n}\\. `)); const bueno = await ve();
      await hoja('Himnos'); await espera(120); await limpio();
      await clics(f, { ms: [60, 150, 250, 400][k % 4] });
      await salio(`dos clics en el himno ${n}`, bueno);
      ok('y no se tocó nada más', !pedidas.some((o) => o.tipo === 'conMusica'), JSON.stringify(pedidas));
    }
  }

  // Lenta: la letra se abre con el segundo clic apretado y sin soltar todavía.
  // El renglón apretado ya no está, y el navegador no cuenta ese clic.
  {
    await hoja('Himnos'); await espera(120); await limpio();
    const f = p.locator('[data-himno]').nth(4); const n = await f.getAttribute('data-himno');
    const b = await f.boundingBox();
    await p.mouse.move(b.x + b.width * 0.4, b.y + b.height / 2);
    await c.conLoPedidoEnCamino(async () => {
      await p.mouse.down({ clickCount: 1 }); await p.mouse.up({ clickCount: 1 });
      await p.mouse.down({ clickCount: 2 });
    });
    await f.waitFor({ state: 'detached' });
    await p.mouse.up({ clickCount: 2 }); await espera(250);
    await salio(`si la letra se abre en medio del segundo clic, sale: himno ${n}`, new RegExp(` ${n}\\. `));
    await limpio();
  }

  // Lo encontrado: el capítulo se abre y queda otro versículo debajo.
  for (const [q, ks] of [['jehova es mi', [0, 1, 3]], ['no se turbe', [2, 3]]]) for (const k of ks) {
    await tecla('Escape'); await escribir(q); const f = p.locator('[role=option]').nth(k); await f.waitFor();
    // La última letra tiene que haber llegado: si no, la lista es otra.
    await ok('se escribió todo', () => pedidas.at(-1)?.texto === q); await espera(150);
    const cita = (await f.locator('span span').first().innerText()).trim();
    pedidas = [];
    await clics(f, { x: 0.25 });
    await salio(`dos clics en lo encontrado, ${cita}`, new RegExp(`${cita} `));
    await limpio();
  }

  // Con la última letra todavía viajando, lo que se toca es lo que se ve.
  for (const boton of [false, true]) {
    await tecla('Escape'); await escribir('no se turb'); const f = p.locator('[role=option]').nth(3); await f.waitFor();
    await ok('se escribió casi todo', () => pedidas.at(-1)?.texto === 'no se turb'); await espera(300);
    const cita = (await f.locator('span span').first().innerText()).trim();
    await c.conLoPedidoEnCamino(async () => {
      pedidas = [];
      await tecla('e');
      if (boton) { await f.hover(); await f.getByRole('button', { name: /^Proyectar/ }).click(); } else await clics(f, { x: 0.25, ms: 80 });
    });
    await espera(500);
    await salio(`con la lista por cambiar, ${cita}`, new RegExp(`${cita} `));
    await limpio();
  }

  // Un capítulo ya abierto: un versículo del borde.
  await escribir('sal119:1'); await espera(120); await tecla('Enter'); await espera(300); await limpio();
  for (const ms of [0, 150]) for (const cual of [0, -1]) {
    const i = await p.evaluate((cual) => [...document.querySelectorAll('[data-i]')].filter((e) => { const b = e.getBoundingClientRect(); return b.top > 140 && b.bottom < 720; }).at(cual).dataset.i, cual);
    pedidas = [];
    await clics(p.locator(`[data-i="${i}"]`), { ms });
    await salio(`dos clics en el versículo ${+i + 1}, ${ms} ms`, new RegExp(`Salmos? 119:${+i + 1} `));
    await limpio();
  }
  // Un clic en un versículo que ya se ve no mueve la página.
  const alto = () => p.locator('[data-i="2"]').evaluate((e) => e.parentElement.scrollTop);
  await escribir('sal119:1'); await espera(120); await tecla('Enter'); await espera(300); await limpio();
  const antes = await alto();
  await p.locator('[data-i="4"]').click(); await espera(200);
  ok('elegir lo que se ve no corre la página', (await alto()) === antes, `${antes} ${await alto()}`);

  // Con Shift, el rango entero.
  await p.locator('[data-i="1"]').click(); pedidas = []; await p.keyboard.down('Shift'); await clics(p.locator('[data-i="3"]')); await p.keyboard.up('Shift');
  await salio('Shift y dos clics', /Salmos? 119:2 /);
  ok('mandan el rango que eligió el primero', pedidas.filter((o) => o.tipo === 'clic').length === 1, JSON.stringify(pedidas));
  await limpio();

  // Tres o cuatro clics de los nervios son dos.
  await hoja('Himnos'); await espera(120); pedidas = [];
  await clics(p.locator('[data-himno]').nth(5), { n: 4, ms: 110 });
  ok('cuatro clics mandan una vez', mandadas() === 1, JSON.stringify(pedidas));
  await limpio();

  // El programa, lo ya mostrado y las canciones.
  for (const q of ['jn316', 'sal231', 'jn11', 'h61']) { await escribir(q); await espera(100); await tecla('Control+l', 'Escape'); await espera(100); }
  const filas = p.locator('[data-fila]');
  await limpio();
  await clics(filas.nth(0)); await salio('dos clics en una fila del programa', /Juan 3:16/); await limpio();
  await clics(filas.nth(3)); await salio('y en la de un himno', / 61\. /); await limpio();
  await p.getByRole('button', { name: 'Inicio' }).click(); await espera(100); pedidas = [];
  const mostrado = p.getByRole('region', { name: 'Ya mostrados' }).locator('[data-elige]').nth(1);
  ok('lo ya mostrado se elige', (await mostrado.count()) === 1);
  const cual = (await mostrado.locator('span').first().innerText()).replace(/\D+.*/s, '');
  await clics(mostrado); await salio('dos clics en lo ya mostrado', new RegExp(` ${cual}\\. `));
  await limpio();

  // En un botón, dos clics nunca mandan ni tocan lo que quedó debajo.
  await filas.nth(1).hover();
  const x = filas.nth(1).getByRole('button', { name: 'Quitar' });
  await clics(x, { x: 0.5 });
  ok('dos clics en quitar no mandan', (await ve()) === 'negro' && mandadas() === 0, await ve());
  await ok('y quitan una sola', async () => (await filas.count()) === 3, () => filas.count());
  await tecla('Control+z'); await ok('se deshace', async () => (await filas.count()) === 4);
  await p.locator('[data-seccion]').nth(0).getByRole('button', { name: /^Agregar a/ }).click(); await p.getByRole('menuitem', { name: 'Bienvenida' }).click();
  await p.getByLabel('Nombre en el programa').fill('Bienvenidos'); await p.getByLabel('Lo que lee la iglesia').fill('Buenos días'); await tecla('Control+Enter');
  const aviso = p.locator('[data-fila]', { hasText: 'Bienvenidos' }); await aviso.waitFor(); await limpio();
  await aviso.hover(); await clics(aviso.getByRole('button', { name: 'Corregir' }), { x: 0.5 });
  ok('dos clics en corregir no mandan', (await ve()) === 'negro' && mandadas() === 0, await ve());
  ok('y abren el cuadro', (await p.getByRole('dialog').count()) === 1);
  await tecla('Escape', 'Escape'); await p.getByRole('dialog').waitFor({ state: 'hidden' });
  pedidas = [];
  for (const n of [/^Agregar a/, /^Opciones de/]) { await clics(p.locator('[data-seccion]').first().getByRole('button', { name: n }), { x: 0.5 }); await tecla('Escape'); await espera(80); }
  ok('ni en los de la sección', (await ve()) === 'negro' && mandadas() === 0, JSON.stringify(pedidas));
  // Elegir el libro y el capítulo con dos clics: abajo quedan versículos.
  await hoja('Biblia'); await p.getByRole('button', { name: 'Juan', exact: true }).waitFor().catch(() => hoja('Biblia'));
  pedidas = [];
  await clics(p.getByRole('button', { name: 'Juan', exact: true }), { x: 0.5 });
  ok('dos clics en un libro no abren un capítulo', !pedidas.some((o) => o.tipo === 'abrirCapitulo'), JSON.stringify(pedidas));
  await clics(p.getByRole('button', { name: 'Juan 8', exact: true }), { x: 0.5 });
  ok('ni en un capítulo mandan un versículo', (await ve()) === 'negro' && mandadas() === 0, await ve());
  ok('ni lo dejan listo', !pedidas.some((o) => o.tipo === 'clic'), JSON.stringify(pedidas));
  // Apretar seguido el mismo botón vale cada vez.
  await escribir('jn31'); await espera(120); await tecla('Enter'); await llega(/Juan 3:1 /); pedidas = [];
  await clics(p.getByRole('button', { name: 'Siguiente', exact: true }), { x: 0.5, n: 3, ms: 90 });
  ok('tres clics en Siguiente pasan tres', await llega(/Juan 3:4 /), await ve());
  // «Proyectar» con dos clics manda una vez.
  await limpio(); await p.locator('[data-i="8"]').hover(); await clics(p.locator('[data-i="8"]').getByRole('button', { name: 'Proyectar' }), { x: 0.5 });
  await salio('dos clics en Proyectar', /Juan 3:9 /);
  // Y en una máquina lenta, que al segundo todavía muestra el botón.
  await limpio(); await p.locator('[data-i="6"]').hover();
  await c.conDemora(200, async () => { await clics(p.locator('[data-i="6"]').getByRole('button', { name: 'Proyectar' }), { x: 0.5, ms: 100 }); await c.pausa(900); });
  await salio('y si tarda en salir, también una', /Juan 3:7 /);
  const errores = c.errores;
  await c.cerrar();

  // Con el dedo: el navegador no siempre cuenta los toques, y el primero
  // muestra el botón que sale al pasar el mouse.
  c = await abrir();
  ({ panel: p, tecla, escribir, llega, ve, espera } = c);
  anotar();
  // Por el protocolo y no con `hasTouch`: así es una notebook con pantalla
  // táctil, que también tiene mouse.
  const dedo = await p.context().newCDPSession(p);
  const toques = async (loc, { ms = 200, n = 2, x = 0.4 } = {}) => {
    const b = await loc.boundingBox();
    // La hora de cada toque la pone el dedo, no lo cargada que esté la máquina.
    const hora = Date.now() / 1000;
    for (let k = 0; k < n; k++) {
      const timestamp = hora + (k * ms) / 1000;
      await dedo.send('Input.dispatchTouchEvent', { type: 'touchStart', timestamp, touchPoints: [{ x: b.x + b.width * x + k * 6, y: b.y + Math.min(b.height / 2, 20) + k * 4 }] });
      await dedo.send('Input.dispatchTouchEvent', { type: 'touchEnd', timestamp: timestamp + 0.02, touchPoints: [] });
      if (k < n - 1) await c.pausa(ms);
    }
    await espera(300);
  };
  for (const k of [2, 5]) {
    await hoja('Himnos'); await espera(150); await limpio();
    const f = p.locator('[data-himno]').nth(k);
    const n = await f.getAttribute('data-himno');
    await toques(f);
    await salio(`dos toques en el himno ${n}`, new RegExp(` ${n}\\. `));
    await limpio();
  }
  await hoja('Himnos'); await espera(150); pedidas = [];
  const f = p.locator('[data-himno]').nth(3);
  const caja = await f.boundingBox();
  // Donde aparece «Proyectar».
  await f.hover(); const b = await f.getByRole('button', { name: /^Proyectar/ }).boundingBox(); await p.mouse.move(700, 30); await espera(100);
  await toques(f, { n: 1, x: (b.x + b.width / 2 - caja.x) / caja.width });
  ok('un solo toque nunca manda, ni donde aparece el botón', (await ve()) === 'negro' && mandadas() === 0, `${await ve()} ${JSON.stringify(pedidas)}`);
  ok('y elige', pedidas.some((o) => o.tipo === 'prepararHimno'), JSON.stringify(pedidas));

  ok('sin errores en las páginas', !errores.length && !c.errores.length, [...errores, ...c.errores].join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
