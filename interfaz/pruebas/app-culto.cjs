// La promesa sobre la app de verdad: al proyector llega solo lo que se manda.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('culto');
  await medios();
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const quieto = async (que, antes) => { await espera(200); const v = await ve(); ok(que, v === antes, `${antes} -> ${v}`); };
  const dice = (texto) => p.getByText(texto, { exact: false }).first().waitFor({ timeout: 2000 }).then(() => true, () => false);

  ok('abre en negro', (await ve()) === 'negro');
  await ok('la proyección va al otro monitor', async () => (await c.hechos()).includes('proyeccion Some(2)'));
  await escribir('jn316');
  ok('la cita se ve en el panel', await dice('Porque de tal manera'));
  await quieto('escribir no manda', 'negro');
  await tecla('Enter');
  ok('Enter manda', await llega(/Porque de tal manera/));
  await ok('el buscador queda libre', async () => (await p.locator('[data-buscador]').inputValue()) === '');
  await tecla('ArrowDown');
  ok('abajo pasa al 17', await llega(/Juan 3:17/));
  await tecla('ArrowDown', 'ArrowUp', 'ArrowUp');
  ok('arriba vuelve al 16', await llega(/Juan 3:16/));

  // Buscar palabras no toca el proyector; el primer Enter solo elige.
  await escribir('no se turbe');
  await quieto('buscar palabras no manda', await ve());
  let antes = await ve();
  await tecla('ArrowDown', 'ArrowUp', 'Enter'); await c.atendido();
  await quieto('elegir lo deja listo y no manda', antes);
  await escribir('no se turbe'); await p.getByRole('option', { selected: true }).waitFor();
  await tecla('Enter', 'Enter'); await c.atendido();
  await quieto('un Enter repetido por nervios no manda', antes);
  await espera(500);
  await tecla('Enter');
  ok('el Enter siguiente sí', await llega(/Juan 14:/), await ve());

  // Las flechas apuradas mientras se escribe eligen; no avanzan lo que está en vivo.
  antes = await ve();
  await p.evaluate(() => {
    const i = document.querySelector('[data-buscador]');
    i.value = 'corazon'; i.dispatchEvent(new Event('input', { bubbles: true }));
    i.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
  });
  await quieto('una flecha apurada no pasa de versículo', antes);
  await tecla('Escape');
  await quieto('Esc borra lo escrito, sin tocar el proyector', antes);
  await ok('y lo borra', async () => (await p.locator('[data-buscador]').inputValue()) === '');

  // Negro.
  await tecla('Escape');
  ok('Esc: negro', await llega('negro'));
  await tecla('Escape');
  await quieto('Esc otra vez sigue en negro', 'negro');
  await tecla('ArrowDown');
  await quieto('en negro, una flecha no muestra nada', 'negro');
  ok('el panel dice que está en negro', await dice('En negro'));
  await tecla('Shift+F8');
  ok('Shift F8 lo muestra otra vez', await llega(/Juan 14:/));
  await tecla('F8', 'F8');
  ok('F8 siempre es negro', await llega('negro'));
  await tecla('Shift+F8');
  await p.getByRole('button', { name: 'Negro' }).click();
  ok('el botón Negro', await llega('negro'));
  await c.espera(900);
  await p.getByRole('button', { name: 'Negro' }).click();
  await c.espera(300);
  ok('otro clic en Negro no muestra nada', await llega('negro'), '');
  await p.getByRole('button', { name: 'Volver' }).click();
  ok('el botón Volver', await llega(/Juan 14:/));

  // Con un cuadro abierto, el teclado es del cuadro; F8 apaga igual.
  antes = await ve();
  await escribir('sal231'); await espera(80);
  await tecla('F1');
  ok('F1 abre las teclas', await dice('Lo que escribas va siempre al buscador'));
  await tecla('Enter');
  await quieto('Enter con un cuadro abierto no manda', antes);
  if (!(await p.getByRole('dialog').count())) await tecla('F1');
  await tecla('F8');
  ok('F8 apaga con un cuadro abierto', await llega('negro'));
  await tecla('Escape');
  await espera(200);
  await ok('Esc cierra el cuadro', async () => (await p.getByRole('dialog').count()) === 0);
  await ok('y el foco vuelve al buscador', async () => await p.evaluate(() => document.activeElement.matches('[data-buscador]')));
  await tecla('Enter');
  ok('y Enter manda lo que estaba listo', await llega(/Salmos? 23:1/), await ve());

  // Cerrar un cuadro y abrir otro antes de que Rust conteste no traba Enter.
  await tecla('F8'); await llega('negro');
  await escribir('jn316'); await espera(400);
  await c.conDemora(100, async () => {
    await tecla('F1', 'Escape', 'F1'); await espera(700);
    ok('el cuadro que se abrió enseguida sigue abierto', (await p.getByRole('dialog').count()) === 1);
    if (await p.getByRole('dialog').count()) await tecla('Escape');
    await tecla('Enter');
    ok('y al cerrarlo Enter manda', await llega(/Juan 3:16/), await ve());
  });

  // Tecleando sin esperar a nada, cada cita es la que se escribió.
  for (const [cita, re] of [['jn1', /./], ['jn316', /Juan 3:16/], ['rom828', /Romanos 8:28/], ['sal231', /Salmos? 23:1/]]) {
    await escribir(cita); await tecla(cita === 'jn1' ? 'Escape' : 'Enter');
    if (cita !== 'jn1') ok(`de apuro: ${cita}`, await llega(re), await ve());
  }

  // Un clic elige, no manda ni se lleva el foco.
  antes = await ve();
  await p.locator('[data-i="3"]').click();
  await quieto('un clic en un versículo no manda', antes);
  await ok('lo deja listo', async () => await p.locator('[data-i="3"]').getByText('Listo').isVisible());
  await p.locator('[data-i="5"]').click({ modifiers: ['Shift'] });
  await espera(100);
  await ok('Shift y clic toman hasta ahí', async () => (await p.locator('main').getByText('Listo').count()) === 3);
  await tecla('Enter');
  ok('Enter manda lo tocado', await llega(/Salmos? 23:4/), await ve());

  // El fondo nuevo sale con lo próximo que se mande.
  const color = () => c.proyeccion.evaluate(() => { const f = document.querySelector('[style*="background"]'); return f && getComputedStyle(f).backgroundColor; });
  const noche = await color();
  await tecla('Control+t', 'Control+t');
  await espera(200);
  ok('cambiar el fondo no toca el proyector', (await color()) === noche);
  await escribir('jn316'); await tecla('Enter'); await llega(/Juan 3:16/); await espera(200);
  await ok('sale al mandar', async () => (await color()) === 'rgb(255, 255, 255)', async () => await color());

  // Marcar una palabra en el monitor.
  const monitor = p.locator('[data-monitor]').first();
  const caja = await monitor.boundingBox();
  const [px, py] = await c.proyeccion.evaluate(() => { const r = [...document.querySelectorAll('span')].find((s) => /^Porque/.test(s.textContent)).getBoundingClientRect(); return [(r.x + 12) / innerWidth, (r.y + r.height / 2) / innerHeight]; });
  await p.mouse.click(caja.x + caja.width * px, caja.y + caja.height * py);
  await espera(250);
  const marcada = () => c.proyeccion.evaluate(() => [...document.querySelectorAll('span')].filter((s) => s.style.background).map((s) => s.textContent).join(' '));
  await ok('tocar una palabra la resalta', async () => (await marcada()).length > 0, async () => await marcada());
  ok('y el texto es el mismo', /Porque de tal manera/.test(await ve()));
  await p.getByRole('button', { name: 'Quitar marca' }).click();
  await espera(200);
  await ok('y se quita', async () => (await marcada()) === '');
  await escribir('vida eterna'); await tecla('Control+m');
  ok('Ctrl M marca la frase escrita', await c.hasta(async () => /vida eterna/.test(await marcada())), await marcada());

  // Lo de antes.
  await tecla('Control+h'); await espera(100);
  await tecla('Enter');
  ok('Ctrl H prepara lo de antes', await llega(/Salmos? 23/), await ve());

  // El control remoto, con la proyección al frente.
  await c.proyeccion.bringToFront();
  await c.proyeccion.keyboard.press('b');
  ok('el control remoto apaga', await llega('negro'));
  await c.proyeccion.keyboard.press('b');
  await quieto('dos toques pegados son uno: sigue en negro', 'negro');
  await espera(1900);
  await c.proyeccion.keyboard.press('b');
  ok('y vuelve', await llega(/Salmos? 23/));
  await c.proyeccion.keyboard.press('PageDown');
  ok('y pasa', await llega(/Salmos? 23:5/), await ve());
  await p.bringToFront();

  // Mover una pantalla de lugar, duplicarlas o quedarse sin proyector.
  await c.pantallas('una');
  ok('sin proyector lo dice', await dice('Se cortó el proyector'));
  ok('y queda en negro', await llega('negro'));
  await c.pantallas('dos');
  await espera(200);
  await ok('al volver el cable, el aviso se va', async () => (await p.getByText('Se cortó el proyector').count()) === 0);
  ok('y no muestra nada solo', (await ve()) === 'negro');

  // Cerrar.
  await tecla('Shift+F8'); await llega(/Salmos? 23/);
  await c.cerrarVentana();
  ok('cerrar con algo en vivo pregunta', await dice('¿Cerrar Versebeam?'));
  antes = await ve();
  await tecla('Escape');
  await quieto('Esc no cierra ni apaga', antes);
  await tecla('F5');
  ok('F5 pregunta', await dice('¿Cerrar la proyección?'));
  await p.getByRole('button', { name: 'Terminar' }).click();
  ok('y la cierra', await llega('negro'));
  ok('el panel ofrece abrirla', await dice('La proyección está cerrada'));

  // Recargar la página de proyección no pierde ni inventa nada.
  await tecla('F5'); await espera(100);
  await escribir('gn1 1'); await tecla('Enter'); await llega(/Génesis 1:1/);
  await c.proyeccion.reload();
  ok('la proyección recargada muestra lo mismo', await llega(/Génesis 1:1/), await ve());
  await p.reload(); await p.locator('[data-buscador]').waitFor();
  await quieto('el panel recargado no cambia el proyector', await ve());
  ok('y sabe qué hay en vivo', await dice('En vivo'));

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
