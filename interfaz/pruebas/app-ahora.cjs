// «Quiero un versículo ahora, quiero un himno ahora»: sin armar un programa,
// con el mouse o el teclado, y el himno con su música.
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { abrir, cuenta } = require('./casa.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('ahora');
  let c = await abrir({ programa: false });
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const hoja = (n) => p.locator('nav').getByRole('button', { name: n, exact: true }).click();
  const dice = (que) => async () => que.test(await p.locator('body').innerText());
  // Lo que suena, según el propio navegador.
  const suena = () => p.evaluate(() => { const a = document.querySelector('audio'); return !!a && !a.paused && !a.error && a.currentTime > 0; });

  ok('el programa no molesta si no se usa', (await p.locator('[data-seccion]').count()) === 0);

  // Un versículo con el mouse, sin escribir nada.
  await hoja('Biblia');
  await p.getByRole('button', { name: 'Juan', exact: true }).click();
  await p.getByRole('button', { name: 'Juan 3', exact: true }).click();
  await p.locator('[data-i="15"]').waitFor();
  ok('elegir el capítulo no muestra nada', (await ve()) === 'negro', await ve());
  await p.locator('[data-i="15"]').click(); await espera(150);
  ok('un clic solo lo deja listo', (await ve()) === 'negro', await ve());
  await espera(500);
  await p.locator('[data-i="15"]').dblclick();
  ok('dos clics lo proyectan', await llega(/Porque de tal manera.*Juan 3:16/), await ve());
  await p.locator('[data-i="16"]').hover();
  await p.locator('[data-i="16"]').getByRole('button', { name: 'Proyectar' }).click();
  ok('el botón también', await llega(/Juan 3:17/), await ve());

  // Por palabras y en un solo paso.
  await escribir('no se turbe vuestro corazon'); await p.locator('[role=option]').first().waitFor();
  // El foco no sale del buscador: el lector de pantalla se entera por él.
  const campo = p.getByRole('combobox', { name: /^Buscar/ });
  const elegido = () => p.evaluate(() => {
    const x = document.querySelector('[data-buscador]');
    const o = document.getElementById(x.getAttribute('aria-activedescendant'));
    return o?.ariaSelected === 'true' && document.getElementById(x.getAttribute('aria-controls'))?.contains(o) && x.ariaExpanded === 'true' ? o.innerText : '';
  });
  await ok('el buscador dice qué quedó elegido', async () => /Juan 14:1\b/.test(await elegido()), elegido);
  await tecla('ArrowDown');
  await ok('y qué eligen las flechas', async () => (await elegido()) !== '' && !/Juan 14:1\b/.test(await elegido()), elegido);
  await tecla('ArrowUp');
  await ok('ida y vuelta', async () => /Juan 14:1\b/.test(await elegido()), elegido);
  await tecla('Control+Enter');
  ok('Ctrl Enter proyecta lo encontrado', await llega(/No se turbe.*Juan 14:/), await ve());
  await ok('vacío, no nombra nada', async () => (await campo.getAttribute('aria-expanded')) === 'false' && (await campo.getAttribute('aria-activedescendant')) === null);

  // Un himno del himnario, por su número: sale con su música.
  await escribir('h61'); await tecla('Enter');
  ok('sale el himno con su número', await llega(/Santo.*61\. Santo, santo, santo/), await ve());
  await ok('y suena', suena);
  ok('la letra va por la primera estrofa', /omnipotente/.test(await ve()), await ve());
  // La música llega a la segunda estrofa y la letra pasa sola.
  await p.evaluate(() => { document.querySelector('audio').currentTime = 41.5; });
  ok('la letra pasa con la música', await llega(/En numeroso coro/), await ve());
  await tecla('ArrowUp');
  ok('las flechas mandan igual', await llega(/omnipotente/), await ve());
  await tecla('Escape');
  ok('Esc apaga', await llega('negro'), await ve());
  await tecla('Shift+F8'); await llega(/omnipotente/);

  // Otro, desde la lista y sin música.
  await hoja('Himnos');
  await p.getByRole('radio', { name: 'Solo letra' }).click();
  await p.locator('[data-himno="378"]').scrollIntoViewIfNeeded().catch(() => {});
  await p.mouse.move(300, 400);
  for (let i = 0; i < 12 && !(await p.locator('[data-himno="378"]').isVisible()); i++) { await p.mouse.wheel(0, 200); await espera(50); }
  await p.locator('[data-himno="378"]').hover();
  await p.locator('[data-himno="378"]').getByRole('button', { name: /^Proyectar/ }).click();
  ok('un himno desde la lista', await llega(/378\./), await ve());
  await espera(300);
  ok('solo la letra: no suena', !(await suena()));
  await hoja('Himnos'); await p.getByRole('radio', { name: 'Con música' }).click();

  // Dos Biblias a la vez, y ninguna es la de siempre.
  const elegir = async (boton, cual) => { await p.getByRole('button', { name: boton }).click(); await p.getByRole('menuitemcheckbox', { name: cual, exact: true }).click(); };
  await hoja('Biblia');
  const empieza = (que, r) => ok(que, async () => { const b = p.getByRole('button', { name: r }); return (await b.getAttribute('aria-label')).startsWith((await b.innerText()).trim()); });
  await empieza('el nombre de la versión empieza con lo que se ve', /Versión: /);
  await empieza('y el de la otra', /Otra versión al lado/);
  await elegir(/Versión: /, 'Reina Valera Gómez');
  await ok('avisa cuál quedó', dice(/Ahora se lee con la Reina Valera Gómez/));
  await elegir('Otra versión al lado', 'King James Version');
  await ok('y las dos', dice(/Salen las dos: Reina Valera Gómez y King James Version/));
  await empieza('elegida, también', /Otra versión al lado/);
  await escribir('jn316'); await tecla('Enter');
  ok('salen las dos', await llega(/Porque de tal manera.*Reina Valera Gómez.*For God so loved|Porque de tal manera.*For God so loved/), await ve());
  await espera(1200);
  const copia = fs.mkdtempSync(path.join(os.tmpdir(), 'versebeam-copia-'));
  fs.cpSync(c.carpeta, copia, { recursive: true });
  const errores = c.errores;
  await c.cerrar();

  // La próxima vez, con las mismas dos.
  c = await abrir({ programa: false, antes: (carpeta) => fs.cpSync(copia, carpeta, { recursive: true }) });
  fs.rmSync(copia, { recursive: true });
  await c.panel.locator('nav').getByRole('button', { name: 'Biblia', exact: true }).click();
  await ok('se acuerda de las dos', async () => (await c.panel.getByRole('button', { name: 'Versión: Reina Valera Gómez' }).count()) === 1 && /KJV|King James/.test(await c.panel.getByRole('button', { name: 'Otra versión al lado' }).innerText()));
  await c.escribir('jn316'); await c.tecla('Enter');
  ok('y salen', await c.llega(/For God so loved/), await c.ve());
  await c.panel.getByRole('button', { name: 'Otra versión al lado' }).click(); await c.panel.getByRole('menuitemcheckbox', { name: 'Ninguna: una sola' }).click();
  await c.escribir('jn316'); await c.tecla('Enter');
  ok('se vuelve a una sola', await c.llega(/^(?!.*For God).*Reina Valera Gómez$/), await c.ve());

  // El programa aparece cuando se usa.
  ok('todavía escondido', (await c.panel.locator('[data-seccion]').count()) === 0);
  await c.escribir('h302'); await c.espera(100); await c.tecla('Control+l');
  await ok('aparece al sumar algo', async () => (await c.panel.locator('[data-titulo="Grato es contar la historia"]').count()) === 1);
  await c.panel.getByRole('button', { name: 'Esconder el programa' }).click();
  await ok('se esconde', async () => (await c.panel.locator('[data-seccion]').count()) === 0);
  await c.panel.getByRole('button', { name: /^Programa/ }).click();
  await ok('y vuelve', async () => (await c.panel.locator('[data-seccion]').count()) > 0);

  ok('sin errores en las páginas', !errores.length && !c.errores.length, [...errores, ...c.errores].join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
