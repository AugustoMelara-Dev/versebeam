// Lo que no se proyecta (oración, sermón), los programas para empezar y la
// lectura por turnos: en el panel, en la plataforma y en el celular.
const { abrir, cuenta } = require('./casa.cjs');

(async () => {
  const { ok, fin } = cuenta('momento');
  const c = await abrir({ pantallas: 'tres', programa: false });
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const d = p.getByRole('dialog');
  const foto = async (x, n) => process.env.FOTO && x.screenshot({ path: `${process.env.FOTO}-${n}.png` });
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const seOye = (n) => fila(n).getAttribute('aria-label');
  const filas = () => p.locator('[data-fila]').evaluateAll((f) => f.map((x) => x.dataset.titulo).join('|'));
  const seccion = (n) => p.locator('[data-seccion]').nth(n);
  const opciones = async (que) => { await p.getByRole('button', { name: 'Opciones del programa' }).click(); await p.getByRole('menuitem', { name: que }).click(); };

  // Desde la pantalla vacía, sin buscarlo.
  await foto(p, 'inicio');
  await p.getByRole('button', { name: 'Empezar con una plantilla' }).click();
  await foto(p, 'plantillas');
  await ok('la primera tiene el foco', () => d.getByRole('button', { name: /^Escuela Sabática y culto/ }).evaluate((b) => b === document.activeElement));
  await tecla('Enter');
  await ok('la plantilla llena el programa', async () => /^Bienvenida\|Himno por elegir.*Posludio$/.test(await filas()), filas);
  await ok('y cierra el cuadro', async () => (await d.count()) === 0);
  await foto(p, 'sabado');
  await p.setViewportSize({ width: 1024, height: 768 });
  await foto(p, 'sabado-1024');
  await p.setViewportSize({ width: 1366, height: 768 });

  // Con algo, primero pregunta; Esc es que no, y Ctrl Z lo trae de vuelta.
  const antes = await filas();
  await opciones('Empezar con una plantilla');
  await d.getByRole('button', { name: /^Culto breve/ }).click();
  await p.getByText('¿Cambiar el programa que tenés?').waitFor();
  ok('preguntar no lo cambia', (await filas()) === antes);
  await foto(p, 'pregunta');
  await tecla('Escape');
  await ok('Esc es que no', async () => (await d.count()) === 0 && (await filas()) === antes);
  await opciones('Empezar con una plantilla');
  await d.getByRole('button', { name: /^Culto breve/ }).click();
  await p.getByRole('button', { name: 'Usar la plantilla' }).click();
  await ok('diciendo que sí, cambia', async () => /^Anuncios\|Himno por elegir\|Oración/.test(await filas()), filas);
  await p.getByRole('button', { name: 'Deshacer' }).click();
  await ok('y Deshacer trae el que estaba', async () => (await filas()) === antes);
  await opciones('Empezar con una plantilla');
  await d.getByRole('button', { name: /^Culto breve/ }).click();
  await p.getByRole('button', { name: 'Usar la plantilla' }).click();
  await ok('otra vez', async () => /^Anuncios/.test(await filas()));

  // Lo que estaba por elegir se cambia por lo elegido, en su lugar.
  await fila('Himno por elegir').hover();
  await fila('Himno por elegir').getByRole('button', { name: 'Poner algo en su lugar' }).click();
  await escribir('sal 23');
  await espera(80);
  await tecla('Control+l', 'Escape');
  await ok('va donde estaba el hueco', async () => /^Anuncios\|Salmos 23\|Oración/.test(await filas()), filas);

  // También sin mouse: Ctrl L en la fila, ya sin nada escrito.
  await espera(0);
  await fila('Himno por elegir').focus();
  await tecla('Control+l');
  await ok('Ctrl L en un momento pasa al buscador', () => p.locator('[data-buscador]').evaluate((b) => b === document.activeElement));
  await p.getByText('Buscá lo que va en lugar de «Himno por elegir»').waitFor();
  await escribir('sal 24');
  await espera(80);
  await tecla('Control+l', 'Escape');
  await ok('y lo que se agrega va en su lugar', async () => !/Himno por elegir/.test(await filas()) && /Salmos 24\|(?!$)/.test(await filas()), filas);
  await espera(0);
  await tecla('Control+z');
  await ok('Ctrl Z trae el hueco', async () => /Himno por elegir/.test(await filas()), filas);
  // Con algo escrito, Ctrl L agrega eso al final, como siempre.
  await escribir('sal 25');
  await espera(80);
  await fila('Himno por elegir').focus();
  await tecla('Control+l');
  await ok('con algo escrito, Ctrl L lo agrega', async () => /Himno por elegir/.test(await filas()) && /Salmos 25/.test(await filas()), filas);
  await p.locator('[data-buscador]').focus();
  await tecla('Escape');
  await espera(80);
  await tecla('Control+z');
  await ok('y se deshace', async () => !/Salmos 25/.test(await filas()), filas);

  // Un momento con su gente y su tiempo.
  await fila('Oración').focus();
  await tecla('F2');
  await d.getByLabel('Quién lo hace').fill('Ana');
  await d.getByLabel('Minutos').fill('3');
  await foto(p, 'momento');
  await tecla('Enter');
  await ok('dice quién y cuánto', async () => /Oración\s*Ana\s*3 min/.test(await fila('Oración').innerText()), async () => await fila('Oración').innerText());
  await seccion(0).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: /^Momento/ }).click();
  await d.getByLabel('Qué es').fill('Presentación de un niño');
  await tecla('Enter');
  await ok('con el nombre alcanza', async () => /Presentación de un niño$/.test(await filas()), filas);

  // Por turnos, desde la fila.
  await fila('Salmos 23').hover();
  await fila('Salmos 23').getByRole('button', { name: 'Leer por turnos' }).click();
  await ok('la fila dice que es por turnos', async () => await seOye('Salmos 23') === 'Salmos 23, Por turnos', () => seOye('Salmos 23'));
  await p.mouse.move(700, 5);
  await ok('y se ve', () => fila('Salmos 23').locator('> .lucide-users-round').isVisible());
  await ok('un momento dice quién y cuánto, también al oído', async () => await seOye('Oración') === 'Oración, Ana, 3 min', () => seOye('Oración'));
  ok('hasta acá no salió nada', (await ve()) === 'negro');

  // La plataforma y el celular.
  await p.getByRole('button', { name: 'Menú' }).click();
  await p.getByRole('menuitem', { name: 'Celular' }).click();
  await d.getByRole('switch').click();
  await d.locator('[data-pin]').waitFor();
  const pin = await d.locator('[data-pin]').textContent();
  const dir = `http://${(await d.textContent()).match(/127\.0\.0\.1:\d{4,5}/)[0]}`;
  const entrar = async (ruta, viewport) => {
    const t = await (await c.navegador.newContext({ viewport, locale: 'es-AR' })).newPage();
    await t.goto(dir + ruta);
    await t.locator('#pin').fill(pin);
    return t;
  };
  const tablet = await entrar('/plataforma', { width: 1280, height: 800 });
  const celular = await entrar('', { width: 390, height: 844 });
  const dice = (t) => t.evaluate(() => document.body.innerText.replace(/\s+/g, ' '));
  await celular.locator('[data-momento]').first().waitFor();
  await tecla('Escape');

  // El programa pasa por todo; sale solo lo que se proyecta.
  ok('no dice que lo deja listo', (await p.getByRole('button', { name: /^Pasar a esto/ }).count()) === 1);
  await tecla('Control+ArrowDown');
  await ok('el primero es un momento: queda marcado', async () => /Ahora/.test(await fila('Anuncios').innerText()), async () => await fila('Anuncios').innerText());
  ok('y se oye', (await seOye('Anuncios')) === 'Anuncios, Ahora' && (await fila('Anuncios').getAttribute('aria-current')) === 'true', await seOye('Anuncios'));
  await espera(600);
  await tecla('Enter', 'Enter');
  await espera(200);
  ok('Enter sobre un momento no manda nada', (await ve()) === 'negro', await ve());
  await ok('la plataforma dice por dónde va', async () => /Ahora Anuncios.*Sigue Salmos 23/.test(await dice(tablet)), () => dice(tablet));
  await tecla('Control+ArrowDown');
  await p.getByRole('button', { name: 'Por turnos', exact: true }).waitFor();
  await foto(p, 'turnos-listo');
  const entra = () => p.getByRole('button', { name: 'Por turnos', exact: true }).evaluate((b) => { const a = b.closest('aside').getBoundingClientRect(); const r = b.getBoundingClientRect(); return r.right <= a.right - 16 && r.left >= a.left + 16; });
  await ok('el botón entra en su lado', entra);
  await p.setViewportSize({ width: 1024, height: 768 });
  await ok('también en una pantalla chica', entra);
  await foto(p, 'turnos-listo-1024');
  await p.setViewportSize({ width: 1366, height: 768 });
  await espera(600);
  await tecla('Enter');
  ok('empieza quien dirige', await llega(/^Lector .*Jehová es mi pastor/), await ve());
  await foto(c.proyeccion, 'lector');
  const peso = () => c.proyeccion.evaluate(() => Math.max(...[...document.querySelectorAll('#raiz span')].filter((s) => s.textContent.length > 12 && !/Salmos|Valera/.test(s.textContent)).map((s) => +getComputedStyle(s).fontWeight)));
  const fino = await peso();
  await tecla('ArrowDown');
  ok('después, todos', await llega(/^Todos En lugares/), await ve());
  ok('con otra letra, no solo otro nombre', (await peso()) > fino, `${fino} ${await peso()}`);
  await foto(c.proyeccion, 'todos');
  await foto(p, 'turnos-vivo');

  await ok('la fila en vivo se oye', async () => (await seOye('Salmos 23')) === 'Salmos 23, Por turnos, En vivo' && (await fila('Salmos 23').getAttribute('aria-current')) === 'true', () => seOye('Salmos 23'));

  const vivo = await ve();
  await tecla('Control+ArrowDown');
  await ok('la oración se marca', async () => /Ahora/.test(await fila('Oración').innerText()));
  await espera(600);
  await tecla('Enter');
  await fila('Oración').focus();
  await tecla('Enter', 'Enter');
  await espera(200);
  ok('y la iglesia sigue viendo lo mismo', (await ve()) === vivo, await ve());
  await ok('la plataforma dice quién y cuánto', async () => /Ahora Oración Ana · 3 min/.test(await dice(tablet)), () => dice(tablet));
  await ok('el celular también, y no se aprieta', async () => /Oración · Ana · 3 min Ahora/.test(await dice(celular)) && (await celular.locator('section button', { hasText: 'Oración' }).count()) === 0, () => dice(celular));
  await foto(p, 'momento-vivo');
  await p.setViewportSize({ width: 1024, height: 768 });
  await foto(p, 'momento-vivo-1024');
  await p.setViewportSize({ width: 1366, height: 768 });
  await foto(tablet, 'plataforma');
  await foto(celular, 'celular');
  for (const [w, h] of [[1024, 768], [1920, 1080], [800, 1280]]) {
    await tablet.setViewportSize({ width: w, height: h });
    await ok(`la plataforma entra en ${w}×${h}`, () => tablet.evaluate(() => [...document.querySelectorAll('time,[data-monitor],p')].every((e) => { const r = e.getBoundingClientRect(); return r.left >= 0 && r.top >= 0 && r.right <= innerWidth + 1 && r.bottom <= innerHeight + 1; })));
    await foto(tablet, `plataforma-${w}`);
  }

  // Al abrir de nuevo está todo.
  const queda = await filas();
  await espera(700);
  await p.reload();
  await p.locator('[data-buscador]').waitFor();
  await ok('sigue al recargar', async () => (await filas()) === queda && /Por turnos/.test(await seOye('Salmos 23')));
  // Con la tecla apretada de más, lo que está listo no cae en el hueco.
  await fila('Salmos 23').click();
  await p.getByText('Nada listo').waitFor({ state: 'detached' });
  await fila('Oración').focus();
  const quedan = await filas();
  await p.keyboard.down('Control');
  for (let i = 0; i < 3; i++) await p.keyboard.down('l');
  await p.keyboard.up('l');
  await p.keyboard.up('Control');
  await espera(150);
  ok('Ctrl L apretado de más no llena el hueco', (await filas()) === quedan && await p.getByText('Buscá lo que va en lugar de «Oración»').isVisible(), await filas());
  ok('sin errores', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error('momento:', e); process.exit(1); });
