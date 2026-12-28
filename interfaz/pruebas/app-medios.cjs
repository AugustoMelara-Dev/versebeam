// Videos, audios, imágenes y PDF: nada suena ni aparece hasta mandarlo, y
// negro siempre calla.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('medios');
  const m = await medios();
  const c = await abrir();
  const { panel: p, proyeccion: q, tecla, escribir, llega, ve, espera } = c;
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const mandar = async (n) => { await fila(n).click(); await espera(550); await tecla('Enter'); };
  const video = () => q.evaluate(() => { const v = [...document.querySelectorAll('video')].find((x) => getComputedStyle(x).visibility !== 'hidden'); return v ? { t: v.currentTime, corre: !v.paused, volumen: v.volume } : null; });
  const suena = () => p.evaluate(() => [...document.querySelectorAll('audio')].filter((a) => !a.paused).length);
  // Cualquier cosa que suene en la proyección, aunque no se vea.
  const suenaAlla = () => q.evaluate(() => [...document.querySelectorAll('video,audio')].filter((a) => !a.paused && !a.muted).length);
  const dice = (texto) => p.getByText(texto).first().waitFor({ timeout: 2500 }).then(() => true, () => false);
  const pasa = async (f, ms = 2500) => { const h = Date.now() + ms; while (Date.now() < h) { if (await f()) return true; await espera(20); } return false; };

  await c.elegira(m.video, m.corto, m.roto, m.audio, m.imagen, m.pdf);
  await p.locator('[data-seccion]').nth(1).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: 'Video, audio, imagen o PDF' }).click();
  await fila('Sermon').waitFor();

  await fila('Informativo').click(); await espera(600);
  ok('un video listo no se ve', (await ve()) === 'negro');
  ok('ni suena', (await suenaAlla()) === 0);
  await tecla('Enter');
  ok('Enter lo pasa', await llega('video corre'), await ve());
  ok('avanza', await pasa(async () => (await video())?.t > 0.4));
  ok('dice cuánto falta', await dice(/faltan 0:5\d/));
  await tecla('Control+Space');
  ok('Ctrl Espacio lo pausa', await pasa(async () => (await video())?.corre === false));
  await tecla('F8');
  ok('negro', await llega('negro'));
  await tecla('Shift+F8'); await pasa(video); await espera(250);
  ok('volver respeta la pausa', (await video())?.corre === false, JSON.stringify(await video()));
  await tecla('Control+Space');
  ok('sigue', await pasa(async () => (await video())?.corre));
  await tecla('F8');
  ok('negro lo calla', await pasa(async () => (await suenaAlla()) === 0));
  const t0 = await q.evaluate(() => Math.max(0, ...[...document.querySelectorAll('video')].map((v) => v.currentTime)));
  await espera(700);
  await tecla('Shift+F8');
  ok('vuelve donde estaba', await pasa(async () => { const v = await video(); return v?.corre && v.t < t0 + 0.6; }), JSON.stringify([t0, await video()]));

  // Buscar mientras corre no lo corta; mandar otra cosa sí.
  await escribir('jn316'); await espera(150);
  ok('escribir no corta el video', (await video())?.corre === true);
  await tecla('Enter');
  ok('el versículo lo tapa', await llega(/Juan 3:16/), await ve());
  ok('y no queda sonando', (await suenaAlla()) === 0);

  // Al terminar, negro.
  await mandar('Corto');
  ok('el corto sale', await llega('video corre'));
  ok('al terminar queda en negro', await llega('negro', 6000), await ve());
  await espera(300);
  ok('y nada suena', (await suenaAlla()) === 0);

  // Uno que no se puede.
  await mandar('Roto');
  ok('un video roto lo dice', await dice(/Roto/) && await dice(/No se pud/));
  ok('y el proyector queda en negro', (await ve()) === 'negro', await ve());
  await escribir('jn316'); await tecla('Enter');
  ok('el que sigue sale', await llega(/Juan 3:16/));

  await mandar('Cartel');
  ok('una imagen', await llega('imagen'), await ve());
  await mandar('Sermon');
  ok('un PDF', await llega('pdf', 5000), await ve());
  const hoja = () => p.getByText(/^\d de 3$|Página \d de 3/).first().innerText().catch(() => '');
  ok('dice qué página', await pasa(async () => /1 de 3/.test(await hoja())), await hoja());
  await tecla('ArrowDown');
  ok('abajo pasa la página', await pasa(async () => /2 de 3/.test(await hoja())), await hoja());

  // La música no toca la pantalla.
  const antes = await ve();
  await mandar('Llamado');
  ok('la música suena', await pasa(async () => (await suena()) === 1));
  ok('sin cambiar el proyector', (await ve()) === antes, await ve());
  ok('el proyector no la repite', (await suenaAlla()) === 0);
  await tecla('F8');
  ok('negro también apaga la imagen', await llega('negro'));
  await p.getByRole('button', { name: /Parar la música|Parar/ }).first().click();
  ok('la música para', await pasa(async () => (await suena()) === 0));

  ok('sin errores en las páginas', !c.errores.filter((e) => !/404|MEDIA|Failed to load/.test(e)).length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
