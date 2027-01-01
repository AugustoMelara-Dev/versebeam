// La guía, los ajustes, los himnos, las canciones y la segunda versión.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('ajustes');
  const m = await medios();
  const c = await abrir({ guia: true });
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const dice = (texto) => c.hasta(() => p.getByText(texto).first().isVisible(), 2500);
  const dialogo = p.getByRole('dialog');
  const menu = async (que) => { await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: que }).click(); };

  // La primera vez sale la guía. Nada de lo que se hace ahí se proyecta.
  ok('la guía sale la primera vez', await dice('Tu iglesia'));
  await p.getByLabel('Nombre de la iglesia').fill('Iglesia de prueba');
  await c.elegira(m.logo);
  await dialogo.getByRole('button', { name: 'Elegir logo' }).click(); await espera(300);
  for (let i = 0; i < 3; i++) {
    await dialogo.getByRole('button', { name: 'Siguiente' }).click({ timeout: 1500 }).catch(() => {});
    await espera(120);
  }
  ok('la práctica está al final', await dice(/Paso 4 de 4/));
  ok('la guía no proyecta nada', (await ve()) === 'negro');
  await dialogo.getByRole('button', { name: /Saltar|Terminar|Empezar/ }).first().click();
  await dialogo.waitFor({ state: 'hidden' }).catch(() => {});
  await ok('la guía se cierra', async () => (await dialogo.count()) === 0);
  await tecla('F6'); await espera(550); await tecla('Enter');
  ok('la portada tiene el nombre', await llega(/Iglesia de prueba/), await ve());

  // Ajustes: lo que está en vivo no cambia.
  await menu('Ajustes');
  const antes = await ve();
  await p.getByLabel('Nombre de la iglesia').fill('Otro nombre'); await tecla('Tab'); await espera(300);
  ok('cambiar el nombre no toca el proyector', (await ve()) === antes, await ve());
  const hojas = await dialogo.locator('nav button').allInnerTexts();
  ok('hay cinco hojas', hojas.length === 5, hojas.join());
  for (const h of hojas) { await dialogo.locator('nav').getByRole('button', { name: h }).click(); await espera(60); ok(`«${h}» tiene algo`, (await dialogo.innerText()).length > 80); }

  await dialogo.locator('nav button').nth(2).click();
  await c.elegira(m.himnario);
  await dialogo.getByRole('button', { name: /carpeta/i }).first().click();
  ok('el himnario se lee', await dice(/3 letras, 3 audios y 0 videos/), (await dialogo.innerText()).slice(0, 400));
  await tecla('Escape'); await ok('Esc cierra Ajustes', async () => !(await dialogo.count()));
  await escribir('h331'); await espera(80);
  ok('el himno se ve en el panel', await dice(/Firmes en la ribera/), `${await p.locator('[data-buscador]').inputValue()} · ${(await p.locator('body').innerText()).slice(0, 600)}`);
  await tecla('Enter');
  ok('sale la primera estrofa', await llega(/Firmes en la ribera/), await ve());
  await tecla('ArrowDown');
  ok('después el coro', await llega(/Vendrá, vendrá/), await ve());
  await tecla('ArrowDown', 'ArrowDown');
  ok('y otra vez el coro', await llega(/Vendrá, vendrá/) , await ve());
  await escribir('corazon en camino'); await c.mandarHallado();
  ok('una letra con tildes viejas sale bien', await llega(/Corazón, camina/), await ve());

  // Canciones.
  await tecla('F7'); await espera(150);
  await p.getByRole('button', { name: /Canción nueva|Nueva/ }).first().click();
  await p.getByRole('textbox', { name: 'Título' }).fill('Una inventada');
  await p.getByRole('textbox', { name: 'Letra' }).fill('Primer renglón\nsegundo\n\nOtra estrofa');
  await dialogo.getByRole('button', { name: 'Guardar' }).click(); await espera(250);
  await ok('la canción se guarda', async () => (await dialogo.count()) === 0);
  await escribir('una inventada'); await c.mandarHallado();
  ok('y sale', await llega(/Primer renglón/), await ve());

  // Segunda versión.
  await menu('Ajustes');
  await dialogo.locator('nav button').nth(2).click();
  await c.elegira(m.biblia);
  await dialogo.getByRole('button', { name: 'Elegir una Biblia' }).click();
  await ok('la segunda versión', async () => p.getByText(/Biblia inventada/).first().isVisible(), '', 2500);
  await tecla('Escape'); await espera(150);
  await escribir('jn316'); await espera(80); await tecla('Enter');
  ok('las dos versiones a la vez', await llega(/Porque de tal manera.*Una frase inventada/), await ve());
  await tecla('Control+d'); await escribir('jn316'); await tecla('Enter');
  ok('Ctrl D deja una sola', await llega(/tenga vida eterna\. Juan 3:16 Reina-Valera 1909$/), await ve());
  await tecla('Control+b'); await escribir('jn316'); await tecla('Enter');
  ok('la otra primero', await llega(/^Una frase inventada/), await ve());

  await espera(900);
  const guardado = fs.readdirSync(c.carpeta);
  for (const f of ['portada.txt', 'canciones.txt', 'segunda.txt', 'opciones.txt']) ok(`guarda ${f}`, guardado.includes(f), guardado.join());
  await ok('con el nombre nuevo', async () => /Otro nombre/.test(fs.readFileSync(path.join(c.carpeta, 'portada.txt'), 'utf8')));

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
