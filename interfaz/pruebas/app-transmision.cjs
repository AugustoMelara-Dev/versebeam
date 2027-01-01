// La página para OBS: el texto en vivo sobre la cámara, sin PIN, y nada de lo
// que la iglesia no ve.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

/** Lo que OBS muestra detrás. */
const CAMARAS = { clara: 'linear-gradient(135deg,#fff,#d9e4ea 60%,#f6efe0)', oscura: 'linear-gradient(135deg,#050507,#23201c 70%,#0b0b0d)' };

(async () => {
  const { ok, fin } = cuenta('transmision');
  const m = await medios();
  const c = await abrir();
  const p = c.panel;
  const d = p.getByRole('dialog');
  await p.getByRole('button', { name: 'Menú' }).click();
  await p.getByRole('menuitem', { name: 'Celular' }).click();
  const parte = d.locator('[data-transmision]');
  await parte.getByText('Encendé «Usar un celular»').waitFor();
  ok('apagado no hay dirección', !/127\.0\.0\.1/.test(await d.textContent()));
  await d.getByRole('switch').click();
  await parte.getByRole('button', { name: 'Copiar' }).waitFor();
  await p.context().grantPermissions(['clipboard-read', 'clipboard-write'], { origin: c.url });
  await parte.getByRole('button', { name: 'Copiar' }).click();
  await parte.getByText('Copiada').waitFor();
  const url = await p.evaluate(() => navigator.clipboard.readText());
  ok('copia la dirección', /^http:\/\/127\.0\.0\.1:\d+\/transmision$/.test(url), url);
  if (process.env.FOTO) await p.screenshot({ path: `${process.env.FOTO}-panel.png` });
  await d.getByRole('button', { name: 'Cerrar' }).click();

  const obs = await c.navegador.newContext({ viewport: { width: 1920, height: 1080 } });
  const errores = [];
  const fuente = async (u) => {
    const x = await obs.newPage();
    x.on('pageerror', (e) => errores.push(e.message));
    await x.goto(u);
    return x;
  };
  const franja = await fuente(url);
  const entera = await fuente(`${url}?entera`);
  const dice = (x = franja) => x.evaluate(() => document.getElementById('raiz').innerText.replace(/\s+/g, ' ').trim());
  const foto = async (x, nombre) => {
    if (!process.env.FOTO) return;
    for (const [cual, fondo] of Object.entries(CAMARAS)) {
      await x.evaluate((f) => { document.documentElement.style.background = f; }, fondo);
      await x.waitForTimeout(200);
      await x.screenshot({ path: `${process.env.FOTO}-${nombre}-${cual}.png` });
    }
    await x.evaluate(() => { document.documentElement.style.background = ''; });
  };
  const mandar = async (cita) => { await c.escribir(cita); await c.espera(100); await c.tecla('Enter'); };
  /** Dónde está el texto, en partes de la pantalla, y si algo se sale. */
  const lugar = (x) => x.evaluate(() => {
    const e = document.querySelector('[data-texto]');
    const r = e.getBoundingClientRect();
    return { arriba: r.top / innerHeight, abajo: r.bottom / innerHeight, izq: r.left, der: innerWidth - r.right, sale: e.scrollWidth > e.clientWidth + 1, letra: parseFloat(getComputedStyle(e).fontSize) };
  });

  ok('sin nada en vivo no hay nada', await dice() === '');
  ok('se ve la cámara de atrás', await franja.evaluate(() => [document.documentElement, document.body, document.getElementById('raiz')].every((e) => getComputedStyle(e).backgroundColor === 'rgba(0, 0, 0, 0)')));
  await c.escribir('juan 3 16');
  await c.espera(300);
  ok('lo que se escribe no sale', await dice() === '');
  await c.tecla('Enter');
  await ok('sale lo mandado', async () => /de tal manera.*Juan 3:16/.test(await dice()), dice);
  await ok('y en la entera también', async () => /de tal manera/.test(await dice(entera)));
  const l = await lugar(franja);
  ok('es una franja abajo', l.arriba > 0.6 && l.abajo < 1 && l.izq >= 0 && l.der >= 0 && !l.sale, JSON.stringify(l));
  await foto(franja, 'versiculo');
  await foto(entera, 'entera');

  await c.tecla('F8');
  await ok('en negro no hay nada', async () => await dice() === '' && await dice(entera) === '', dice);
  await c.tecla('Shift+F8');
  await ok('vuelve', async () => /de tal manera/.test(await dice()));

  // Por turnos dice a quién le toca, igual que la pared.
  await c.escribir('salmos 23 1-2');
  await c.espera(300);
  await p.locator('button[aria-pressed]', { hasText: 'Por turnos' }).first().click();
  await c.tecla('Enter');
  await ok('por turnos, le toca al lector', async () => /Lector · Salmos 23:1/.test(await dice()), dice);

  // El más largo de la Biblia: entra, y se lee.
  await mandar('ester 8 9');
  await ok('un versículo largo', async () => /Ester 8:9/.test(await dice()), dice);
  await c.espera(200);
  for (const [n, x] of [['franja', franja], ['entera', entera]]) {
    const r = await lugar(x);
    ok(`entra en la ${n}`, r.arriba >= (n === 'franja' ? 0.5 : 0) && r.abajo <= 1 && !r.sale && r.letra >= 25, JSON.stringify(r));
  }
  await foto(franja, 'largo');
  await foto(entera, 'largo-entera');

  // Un himno va por renglones.
  await mandar('h61');
  await ok('un himno, por renglones', async () => await franja.locator('[data-texto] p').count() > 2 && !/Ester/.test(await dice()), dice);
  await c.espera(200);
  const h = await lugar(franja);
  ok('el himno entra', h.arriba > 0.5 && h.abajo < 1 && !h.sale, JSON.stringify(h));
  await foto(franja, 'himno');

  // Un video no: la cámara sigue limpia.
  await c.elegira(m.video);
  await p.getByRole('button', { name: 'Agregar' }).first().click();
  await p.getByRole('menuitem', { name: /Video, audio/ }).click();
  await p.locator('[data-seccion]').getByText('Informativo').first().click();
  await c.espera(600);
  await c.tecla('Enter');
  ok('sale el video', await c.llega('video corre', 6000), await c.ve());
  await ok('y en la transmisión nada', async () => await dice() === '', dice);

  // Una página de otro lado no lo puede leer ni meter adentro de la suya.
  const otra = await obs.newPage();
  await otra.goto(c.url + '/componentes.html');
  ok('otra página no lo lee', await otra.evaluate((u) => fetch(u).then(() => false, () => true), url));

  await mandar('salmos 23 1');
  await ok('otra vez texto', async () => /Jehová es mi pastor/.test(await dice()), dice);
  await p.getByRole('button', { name: /^Celular:/ }).click();
  await d.getByRole('switch').click();
  ok('al apagarlo desaparece', await c.hasta(async () => await dice() === '', 9000), await dice());
  ok('la iglesia sigue igual', /Jehová es mi pastor/.test(await c.ve()), await c.ve());
  ok('sin errores', !errores.length && !c.errores.filter((e) => !/componentes/.test(e)).length, [...errores, ...c.errores].join('\n'));
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error('transmision:', e); process.exit(1); });
