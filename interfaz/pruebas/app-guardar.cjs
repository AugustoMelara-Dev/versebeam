// Lo que no se puede guardar: la línea fija del panel, hasta que se guarda.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('guardar');
  const c = await abrir();
  const { panel: p, tecla, escribir, espera } = c;
  const linea = p.locator('[data-sin-guardar]');
  const programa = path.join(c.carpeta, 'programa.txt');
  ok('sin problemas no hay línea', (await linea.count()) === 0);

  // Una carpeta en el lugar del archivo: escribirlo falla.
  fs.rmSync(programa, { force: true });
  fs.mkdirSync(path.join(programa, 'x'), { recursive: true });
  await escribir('jn316'); await espera(60); await tecla('Control+l', 'Escape');
  const motivo = process.platform === 'win32' ? 'no hay permiso para escribir' : 'el sistema no dejó escribir';
  await ok('dice que no se guarda', async () => new RegExp(`^Sin guardar: ${motivo}`).test(await linea.innerText()));
  await escribir('sal231'); await espera(60); await tecla('Control+l', 'Escape');
  await escribir('gn1 1'); await espera(60); await tecla('Control+l');
  await ok('y sigue aunque haya otros avisos', async () => /está en/.test(await p.locator('footer').innerText()) && (await linea.isVisible()));

  // Ocupa su lugar: no tapa nada ni se sale, tampoco con todo a la vista.
  for (const [width, height] of [[1366, 768], [1024, 768], [960, 600]]) {
    await p.setViewportSize({ width, height }); await espera(150);
    const cabe = await p.evaluate(() => {
      const l = document.querySelector('[data-sin-guardar]'); const r = l.getBoundingClientRect();
      const pie = document.querySelector('footer').getBoundingClientRect(); const arriba = l.previousElementSibling.getBoundingClientRect();
      const t = l.querySelector('span');
      const delante = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
      return { junta: arriba.bottom <= r.top + 1 && r.bottom <= pie.top + 1, entra: pie.bottom <= innerHeight + 1 && r.height <= 46, entera: t.scrollHeight <= t.clientHeight + 1, sola: l.contains(delante) };
    });
    ok(`a ${width}x${height} no tapa nada`, Object.values(cabe).every(Boolean), JSON.stringify(cabe));
    if (process.env.VERSEBEAM_FOTOS) await p.screenshot({ path: path.join(process.env.VERSEBEAM_FOTOS, `sin-guardar-${width}.png`) });
  }

  // Se destraba y nadie toca nada: se guarda solo y la línea se va.
  fs.rmSync(programa, { recursive: true });
  ok('se va sola', await c.hasta(async () => (await linea.count()) === 0, 15_000));
  ok('porque se guardó', /Juan 3:16[\s\S]*Génesis 1:1/.test(fs.readFileSync(programa, 'utf8')));

  ok('sin errores', !c.errores.length, c.errores.join());
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
