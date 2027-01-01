// Lo que un voluntario hace sin querer: Ctrl Enter con un número imposible,
// soltar un PowerPoint, un video que no se ve. Y probar el sonido.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('cuidados');
  const m = await medios();
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve, espera, hasta } = c;
  const filas = () => p.locator('[data-fila]').count();
  const agrega = async (s, que) => { await p.locator('[data-seccion]').nth(s).getByRole('button', { name: /^Agregar a/ }).click(); await p.getByRole('menuitem', { name: que }).click(); await espera(120); };
  const pie = () => p.locator('main > footer').innerText();
  const d = p.getByRole('dialog');

  // Ctrl Enter pasa por lo mismo que el botón.
  const cuantos = async () => { if (await d.count()) return; await agrega(0, 'Cuenta regresiva'); await d.getByText('En unos minutos').click(); };
  for (const n of ['900', '0', '2.5']) {
    await cuantos();
    await d.getByLabel('Cuántos minutos').fill(n); await tecla('Control+Enter'); await espera(200);
    ok(`Ctrl Enter no acepta ${n} minutos`, (await d.count()) === 1 && (await filas()) === 0, await filas());
  }
  await cuantos();
  ok('dice cuántos pueden ser', /1 a 600/.test(await d.innerText()), await d.innerText());
  await d.getByLabel('Cuántos minutos').fill('10'); await tecla('Control+Enter');
  await ok('y 10 sí', () => hasta(async () => (await d.count()) === 0 && (await filas()) === 1));

  // Varios archivos, y algunos no sirven: se nombran, aunque suene música y la
  // pantalla sea chica.
  await escribir('h61'); await espera(120); await tecla('Enter'); await llega(/ 61\. /);
  await c.elegira(m.imagen, m.diapositivas, m.viejo);
  await agrega(1, 'Video, audio, imagen o PDF');
  ok('dice cuáles no entraron', await hasta(async () => /«Sermón\.pptx»/.test(await pie()) && /PDF/.test(await pie()) && /«Bautismo\.avi»/.test(await pie()) && /MP4/.test(await pie())), await pie());
  ok('y el que sirve está', (await filas()) === 2);
  for (const [width, height] of [[1366, 768], [1024, 768], [911, 480]]) {
    await p.setViewportSize({ width, height }); await espera(80);
    const entero = await p.evaluate(() => { const s = document.querySelector('main > footer [role=alert] span'); const f = s?.closest('footer').getBoundingClientRect(); const r = s?.getBoundingClientRect(); return !!s && s.scrollHeight <= s.clientHeight + 1 && r.bottom <= f.bottom && r.width > 200; });
    ok(`se lee entero a ${width}`, entero, await pie());
  }
  await p.setViewportSize({ width: 1366, height: 768 });
  await tecla('F8'); await p.getByRole('button', { name: 'Parar' }).click().catch(() => {});

  // Un video que se oye pero no se ve.
  await c.elegira(m.sinImagen);
  await agrega(1, 'Video, audio, imagen o PDF');
  ok('un video sin imagen se avisa al agregarlo', await hasta(async () => /«Sin imagen»/.test(await pie()) && /MP4/.test(await pie())), await pie());
  await ok('y queda marcado', async () => /No abre/.test(await p.locator('[data-fila]', { hasText: 'Sin imagen' }).innerText()));

  // El sonido de prueba se oye, es suave, y el proyector no se entera.
  await escribir('jn316'); await espera(120); await tecla('Enter'); await llega(/Juan 3:16/);
  const antes = await ve();
  await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: 'Ajustes' }).click();
  await d.locator('nav').getByRole('button', { name: /Pantallas/ }).click();
  // Lo que de verdad llega a la salida.
  await p.evaluate(() => {
    const conectar = AudioNode.prototype.connect;
    window.alto = 0;
    AudioNode.prototype.connect = function (a, ...r) {
      if (a === this.context.destination) {
        const x = this.context.createAnalyser(); conectar.call(this, x);
        const b = new Float32Array(x.fftSize);
        window.oreja = setInterval(() => { x.getFloatTimeDomainData(b); window.alto = Math.max(window.alto, ...b.map(Math.abs)); }, 15);
      }
      return conectar.call(this, a, ...r);
    };
  });
  const probar = d.getByRole('button', { name: 'Probar sonido' });
  ok('hay con qué probar el sonido', (await probar.count()) === 1);
  if (await probar.count()) {
    await probar.click(); await espera(1500);
    const alto = await p.evaluate(() => window.alto);
    ok('suena, y suave', alto > 0.05 && alto <= 0.4, alto);
    const dice = await d.innerText();
    ok('dice qué revisar', /consola/.test(dice) && /auriculares/.test(dice) && /HDMI/.test(dice), dice);
    ok('el proyector sigue igual', (await ve()) === antes, await ve());
    ok('ni hay música puesta', (await p.locator('audio').count()) === 0);
  }
  // Atendido antes de recargar: si no, el pedido se pierde con la página.
  await tecla('Escape'); await espera(0);

  // En inglés, las teclas también.
  await p.addInitScript(() => { const leer = JSON.parse; JSON.parse = (s, ...r) => leer(typeof s === 'string' ? s.replace('"idioma":"es"', '"idioma":"en"') : s, ...r); });
  await p.reload(); await p.locator('[data-fila]').first().waitFor();
  await tecla('F1');
  const teclas = await d.innerText();
  ok('en inglés, las teclas también', /Ctrl Space/.test(teclas) && /\bDel\b/.test(teclas) && !/Espacio|Supr/.test(teclas), teclas);
  await tecla('Escape');
  await p.locator('[data-fila]').first().hover(); await p.locator('[data-fila]').first().getByRole('button', { name: /Remove/ }).hover(); await espera(900);
  const pista = await p.locator('[role=tooltip]').first().innerText().catch(() => '');
  ok('y en las pistas de los botones', /Del/.test(pista), pista);

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
