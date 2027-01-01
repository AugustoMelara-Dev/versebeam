// Un sábado entero, en tiempo real: noventa minutos usando la app sin parar,
// con video, audio, PDF, celular y plataforma. Mira que nada salga sin
// mandarlo, que no se ponga lenta y que no se quede con la memoria.
//   node interfaz/pruebas/sabado.cjs [minutos] [semilla]
// Deja lo que midió en target/sabado.txt.
const fs = require('node:fs');
const path = require('node:path');
const { devices } = require('playwright');
const { abrir } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

const MINUTOS = Number(process.argv[2] ?? 90);
let semilla = Number(process.argv[3] ?? 7);
const azar = (n) => { semilla = (semilla * 1103515245 + 12345) % 2147483648; return Math.floor((semilla / 2147483648) * n); };
const uno = (v) => v[azar(v.length)];
const p95 = (v) => (v.length ? [...v].sort((a, b) => a - b)[Math.min(v.length - 1, Math.floor(v.length * 0.95))] : 0);

(async () => {
  const m = await medios();
  const c = await abrir({ pantallas: 'tres' });
  const { panel: p, proyeccion: q, tecla, escribir, ve, espera } = c;
  const renglones = [];
  const decir = (t) => { console.log(t); renglones.push(t); };
  const mal = [];

  // El programa.
  await p.getByRole('button', { name: 'Menú' }).click();
  await p.getByRole('menuitem', { name: 'Ajustes' }).click();
  await p.getByRole('dialog').getByRole('button', { name: /Himnario/ }).click();
  await c.elegira(m.himnario);
  await p.getByRole('dialog').getByRole('button', { name: /[Ee]legir/ }).first().click();
  await p.getByText('3 letras, 3 audios y 0 videos', { exact: true }).waitFor();
  await tecla('Escape');
  await p.getByRole('dialog').waitFor({ state: 'hidden' });
  for (const x of ['h331', 'juan 3 16', 'h001', 'salmos 23']) { await escribir(x); await espera(100); await tecla('Control+l'); await espera(100); }
  await tecla('Escape');
  await c.elegira(m.video, m.corto, m.audio, m.imagen, m.pdf);
  await p.locator('[data-seccion]').nth(1).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: 'Video, audio, imagen o PDF' }).click();
  await p.locator('[data-fila]', { hasText: 'Sermon' }).waitFor();

  // Un celular y una tablet.
  const d = p.getByRole('dialog');
  await p.getByRole('button', { name: 'Menú' }).click();
  await p.getByRole('menuitem', { name: 'Celular' }).click();
  await d.getByRole('switch').click();
  await d.locator('[data-pin]').waitFor();
  const pin = await d.locator('[data-pin]').textContent();
  const dir = `http://${(await d.textContent()).match(/127\.0\.0\.1:\d{4,5}/)[0]}`;
  const otro = await c.navegador.newContext({ ...devices['iPhone 13'], locale: 'es-AR' });
  const [celular, tablet] = [await otro.newPage(), await otro.newPage()];
  otro.setDefaultTimeout(4000);
  await celular.goto(dir); await celular.locator('#pin').fill(pin);
  await celular.locator('section button').first().waitFor();
  await tablet.goto(`${dir}/plataforma`);
  await tecla('Escape');

  // Al rato el celular se duerme solo: un toque lo despierta, y no manda nada.
  const despertar = async () => { const b = celular.getByText('Tocá para usar'); if (await b.isVisible()) { await b.tap(); await espera(400); } };

  // Lo que se ve, sin lo que cambia solo: el tiempo, y un video que termina.
  const quieto = (v) => (/^video/.test(v) ? 'video' : v.replace(/\d+:\d\d(:\d\d)?/g, '#'));
  const mirar = async () => quieto(await ve());

  const NO_MUESTRAN = [
    ['escribir', async () => { await escribir(uno(['misericordia', 'rom 8', 'h33', 'firmes en', 'jn 14:1'])); await espera(200); await tecla('Escape'); }],
    ['buscar y elegir otro', async () => { await escribir('no se turbe'); await espera(150); await tecla('ArrowDown'); await tecla('ArrowDown'); await tecla('Escape'); }],
    ['dejar listo del programa', () => tecla(uno(['Control+ArrowDown', 'Control+ArrowUp']))],
    ['tocar una fila', () => p.locator('[data-fila]').nth(azar(8)).click()],
    ['ver canciones', async () => { await tecla('F7'); await espera(300); await tecla('F7'); }],
    ['otro fondo', () => tecla('Control+t')],
    ['ajustes', async () => { await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: 'Ajustes' }).click(); await espera(300); await tecla('Escape'); }],
    ['mover en el programa', async () => { await p.locator('[data-fila]').nth(azar(6)).focus(); await tecla(uno(['Alt+ArrowDown', 'Alt+ArrowUp'])); await p.locator('[data-buscador]').focus(); }],
    // Las filas del programa: «Siguiente» y «Negro» sí obedecen a un toque.
    ['tocar en el celular sin mantener', async () => { await despertar(); const b = celular.locator('section:has(h2) button'); await b.nth(azar(await b.count())).tap(); }],
    // En negro, ni «Negro» de más ni «Volver» con un toque muestran nada.
    ['tocar Negro y Volver en el celular, en negro', async () => {
      if ((await ve()) !== 'negro') return;
      await despertar();
      for (const n of ['Negro', 'Volver: mantené apretado']) {
        const b = await celular.getByRole('button', { name: n, exact: true }).boundingBox({ timeout: 500 }).catch(() => null);
        if (b) await celular.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2);
      }
    }],
  ];
  const MUESTRAN = [
    ['un versículo', async () => { await escribir(uno(['jn316', 'sal 23:1', 'ap 14:12', 'is 40:31', '1co 13:4-7', 'ex208'])); await espera(100); await tecla('Enter'); }],
    ['un himno', async () => { await escribir(uno(['h331', 'h001', 'h2'])); await espera(100); await tecla('Enter'); await espera(600); await tecla('Enter'); }],
    ['lo que sigue', async () => { await tecla('Control+ArrowDown'); await espera(700); await tecla('Enter'); }],
    ['siguiente', () => tecla('ArrowDown')], ['siguiente', () => tecla('ArrowDown')], ['siguiente', () => tecla('ArrowDown')],
    ['anterior', () => tecla('ArrowUp')],
    ['negro', () => tecla('F8')], ['volver', () => tecla('Shift+F8')], ['pausa', () => tecla('Control+Space')],
    ['un video', async () => { await p.locator('[data-fila]', { hasText: uno(['Informativo', 'Corto', 'Sermon', 'Cartel', 'Llamado']) }).first().click(); await espera(700); await tecla('Enter'); }],
    ['siguiente desde el celular', async () => { await despertar(); const b = celular.getByRole('button', { name: 'Siguiente', exact: true }); if (await b.isEnabled()) await b.tap(); }],
  ];

  const estado = async (pag, s) => ({ mb: (await s.send('Runtime.getHeapUsage')).usedSize / 1048576, nodos: await pag.evaluate(() => document.getElementsByTagName('*').length) });
  const cdp = [];
  for (const x of [p, q]) { const s = await x.context().newCDPSession(x); await s.send('HeapProfiler.enable'); cdp.push(s); }
  const muestras = [];
  let vistas = 0;
  const muestra = async (minuto) => {
    // Con lo que sobra ya juntado: lo que queda es lo que de verdad se guarda.
    for (const s of cdp) await s.send('HeapProfiler.collectGarbage');
    const [a, b] = [await estado(p, cdp[0]), await estado(q, cdp[1])];
    const t = await c.tardanzas();
    const nuevas = t.slice(vistas).map((x) => x[1]); vistas = t.length;
    const x = { minuto, panel: a.mb, proyeccion: b.mb, nodos: a.nodos + b.nodos, rust: c.memoria(), cuadros: nuevas.length, p95: p95(nuevas) };
    muestras.push(x);
    decir(`min ${String(minuto).padStart(2)} · panel ${x.panel.toFixed(1)} MB · proyección ${x.proyeccion.toFixed(1)} MB · Rust ${x.rust.toFixed(0)} MB · ${x.nodos} nodos · ${x.cuadros} cambios, el 95 % en ${x.p95.toFixed(0)} ms`);
  };

  const inicio = Date.now();
  let minuto = 0;
  let hechas = 0;
  await muestra(0);
  while (Date.now() - inicio < MINUTOS * 60_000) {
    const solo = azar(3) > 0;
    const [que, f] = uno(solo ? NO_MUESTRAN : MUESTRAN);
    const antes = solo ? await mirar() : '';
    try { await f(); } catch (e) { mal.push(`min ${minuto}: no se pudo «${que}»: ${String(e.message).split('\n')[0]}`); await tecla('Escape'); }
    hechas++;
    await espera(400);
    if (solo) {
      const ahora = await mirar();
      // Un video que se terminó solo queda en negro.
      if (ahora !== antes && !(antes === 'video' && ahora === 'negro')) mal.push(`min ${minuto}: «${que}» cambió «${antes.slice(0, 60)}» por «${ahora.slice(0, 60)}»`);
    }
    await espera(300 + azar(2200));
    const va = Math.floor((Date.now() - inicio) / 60_000);
    if (va > minuto && va % (MINUTOS > 20 ? 5 : 1) === 0) await muestra(va);
    minuto = va;
  }
  await muestra(MINUTOS);
  await tecla('F8'); await espera(300);
  if ((await ve()) !== 'negro') mal.push('al final F8 no dejó negro');
  mal.push(...c.errores);

  const [a, z] = [muestras[Math.min(1, muestras.length - 1)], muestras[muestras.length - 1]];
  for (const k of ['panel', 'proyeccion', 'rust', 'nodos']) if (z[k] > a[k] * 1.5 + (k === 'nodos' ? 500 : 15)) mal.push(`crece sin parar: ${k} de ${a[k].toFixed(0)} a ${z[k].toFixed(0)}`);
  for (const x of muestras) if (x.p95 >= 50) mal.push(`min ${x.minuto}: el 95 % de los cambios tardó hasta ${x.p95.toFixed(0)} ms`);
  decir(`${MINUTOS} minutos, ${hechas} acciones, ${vistas} cambios en el proyector: ${mal.length ? `${mal.length} fallas` : 'en verde'}`);
  mal.forEach((x) => decir(`MAL ${x}`));
  fs.writeFileSync(path.join(__dirname, '../../target/sabado.txt'), renglones.join('\n') + '\n');
  await c.cerrar();
  process.exit(mal.length ? 1 : 0);
})();
