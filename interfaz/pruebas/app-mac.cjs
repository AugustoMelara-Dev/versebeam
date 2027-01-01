// En una Mac: las teclas con su nombre de Mac, y ⌘ donde Windows usa Ctrl.
const { abrir, cuenta } = require('./casa.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('mac');
  const c = await abrir({ mac: true });
  const { panel: p, tecla, escribir, llega, espera } = c;
  const filas = () => p.locator('[data-fila]').count();

  await escribir('jn316'); await espera(80); await tecla('Meta+l');
  await ok('⌘L suma al programa', async () => (await filas()) === 1);
  await tecla('Backspace', 'Meta+z');
  await ok('⌘Z deshace', async () => (await filas()) === 0);
  await tecla('Meta+Shift+Z');
  await ok('⇧⌘Z rehace', async () => (await filas()) === 1);
  await tecla('Meta+z');
  await ok('y ⌘Z deshace otra vez', async () => (await filas()) === 0);
  await tecla('Escape', 'Meta+l');
  await ok('los avisos nombran ⌘', async () => /Primero buscá algo: ⌘ L/.test(await p.locator('body').innerText()), () => p.locator('footer').last().innerText());
  await tecla('F1');
  const teclas = await p.getByRole('dialog').innerText();
  ok('la hoja de teclas es la de Mac', /⌘ L/.test(teclas) && /⌃ Espacio/.test(teclas) && /fn ⇧ F8/.test(teclas) && !/Ctrl|Supr|Shift|Alt /.test(teclas), teclas);
  await tecla('Escape'); await espera(100);

  await escribir('jn316'); await espera(80); await tecla('Meta+l', 'Enter');
  await escribir('sal231'); await espera(80); await tecla('Meta+l');
  await ok('hay dos', async () => (await filas()) === 2);
  await p.locator('[data-fila]').first().focus(); await tecla('Backspace');
  await ok('⌫ quita la fila', async () => (await filas()) === 1);
  await escribir('jn316'); await espera(80); await tecla('Enter');
  ok('y se proyecta igual', await llega(/Juan 3:16/));

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
