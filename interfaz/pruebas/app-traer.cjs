// Lo que la iglesia ya tiene: canciones de otros programas y la carpeta del
// himnario como está, con copias, archivos viejos y nombres de mil maneras.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');

(async () => {
  const { ok, fin } = cuenta('traer');
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve } = c;
  const poner = (nombre, texto) => {
    const r = path.join(c.carpeta, 'traer', nombre);
    fs.mkdirSync(path.dirname(r), { recursive: true });
    fs.writeFileSync(r, texto);
    return r;
  };
  const todo = () => p.locator('body').innerText();
  const dice = (que, x) => ok(que, async () => x.test(await todo()), todo);

  const holyrics = poner('holyrics.json', JSON.stringify([
    { title: 'Barca azul', artist: 'Ana', order: '1,2,3,2', lyrics: { paragraphs: [
      { number: 1, description: 'Verso 1', text: 'La barca azul espera' },
      { number: 2, description: 'Coro', text: 'Remen, remen todos' },
      { number: 3, description: 'Verso 2', text: 'El faro está encendido' }] } },
    { title: 'Faro', lyrics: { paragraphs: [{ number: 1, text: 'Un faro inventado' }] } },
    { title: 'Sin letra', lyrics: { paragraphs: [] } }]));
  const opensong = poner('Colina', '<song><title>Colina</title><lyrics>[V1]\n.C  G\n La co__lina verde</lyrics></song>');
  const acordes = poner('molino.cho', '{title: Molino}\n[G]Gira el mo[D]lino');
  const raro = poner('raro.json', '{');

  await tecla('F7');
  await p.getByText('Holyrics', { exact: false }).waitFor();
  await c.elegira(holyrics, opensong, raro);
  await p.getByRole('button', { name: 'Importar' }).click();
  await dice('dice cuántas entraron y nombra las que no', /Se sumaron 3 canciones\. 2 no entraron: Sin letra, raro\.json/);
  await c.soltar(acordes, holyrics);
  await dice('soltadas también entran, y las repetidas se dicen', /Se sumó 1 canción\. 2 ya estaban con ese título/);
  await dice('todas en la lista', /Barca azul[^]*Colina[^]*Faro[^]*Molino/);

  await escribir('barca azul'); await c.mandarHallado();
  ok('sale la primera estrofa', await llega(/La barca azul espera/), await ve());
  for (const x of [/Remen, remen todos/, /El faro está encendido/, /Remen, remen todos/]) {
    await tecla('ArrowDown');
    ok(`sigue ${x}`, await llega(x), await ve());
  }
  await escribir('molino'); await c.mandarHallado();
  ok('sin los acordes', await llega(/Gira el molino/), await ve());

  // La carpeta del himnario.
  const himno = (n) => poner(`himnos/${n}`, 'Uno de prueba\ndos');
  for (const n of ['Himno Nº 2 Arena.txt', '(003) Brisa.txt', 'Nuevo/Letras/Del 1/004 Cima.txt', '._004.mp3', '005 Duna.ppt', 'notas.docx', '006 Eco.txt', '006 Eco - copia.txt']) himno(n);
  const ajustes = async () => {
    await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: 'Ajustes' }).click();
    await p.getByRole('dialog').locator('nav button').nth(2).click();
  };
  await ajustes();
  await c.elegira(path.join(c.carpeta, 'traer', 'himnos'));
  await p.getByRole('dialog').getByRole('button', { name: /carpeta/i }).first().click();
  await dice('los encuentra como estén escritos', /4 letras, 0 audios y 0 videos/);
  await dice('dice qué no se usó', /Archivos sin usar: 3 \(005 Duna\.ppt, notas\.docx, 006 Eco - copia\.txt\)/);
  await dice('y qué hacer con un .ppt', /guardalos como \.pptx/);
  await p.screenshot({ path: path.join(process.env.VERSEBEAM_FOTOS ?? c.carpeta, 'himnario-sin-usar.png') });
  await tecla('Escape'); await c.espera(200);
  await escribir('h5');
  await dice('con la carpeta puesta no pide la carpeta', /El himno 5 no está en la carpeta/);
  await tecla('Escape');

  for (const n of ['001 Made up.txt', '008 Made too.txt', '016 Made three.txt']) poner(`otro/${n}`, 'One line');
  await ajustes();
  await c.elegira(path.join(c.carpeta, 'traer', 'otro'));
  await p.getByRole('dialog').getByRole('button', { name: /carpeta/i }).first().click();
  await dice('otro himnario se dice', /Es otro himnario/);
  await tecla('Escape'); await c.espera(200);
  await escribir('h61');
  await dice('y no saca uno del nuestro', /El himno 61 no está en la carpeta/);

  ok('sin errores en las páginas', !c.errores.length, c.errores.join());
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(1); });
