// Lo que pide una iglesia adventista: citar otra versión y anunciar la puesta
// de sol. Los versículos son inventados: los de verdad tienen dueño.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('iglesia');
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const dialogo = p.getByRole('dialog');
  const archivo = () => { try { return fs.readFileSync(path.join(c.carpeta, 'versiculos.txt'), 'utf8'); } catch { return ''; } };
  const pegar = async (texto) => { await dialogo.getByLabel('Los versículos, con su cita').fill(texto); await dialogo.getByRole('button', { name: 'Agregar', exact: true }).click(); };
  const abrirPegados = async () => {
    await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: 'Ajustes' }).click();
    await dialogo.locator('nav button').nth(2).click();
    await dialogo.getByRole('button', { name: 'Pegar versículos' }).click();
    await dialogo.getByLabel('Los versículos, con su cita').waitFor();
  };

  // En vivo está Juan 14:1 de la 1909.
  await escribir('jn14:1'); await espera(80); await tecla('Enter');
  ok('sale la de siempre', await llega(/Juan 14:1.*1909/), await ve());
  const antes = await ve();

  await abrirPegados();
  await pegar('Juan 14:1-2 (RVR95)\n1 La barca azul espera. 2 Los remos ya están listos.\n\nUn faro inventado. Salmos 23:1');
  await ok('quedan en la lista', async () => (await dialogo.locator('li').count()) === 3, () => dialogo.innerText());
  await ok('el campo queda libre', async () => (await dialogo.getByLabel('Los versículos, con su cita').inputValue()) === '');
  await ok('quedan en el disco', () => /barca azul/.test(archivo()), archivo);
  ok('lo que está en vivo no cambia', (await ve()) === antes, await ve());

  // Un error se dice y no borra lo pegado.
  await pegar('Un texto sin nada');
  await ok('dice qué falta', async () => /ninguna cita/.test(await dialogo.getByRole('alert').innerText()));
  ok('lo escrito sigue', (await dialogo.getByLabel('Los versículos, con su cita').inputValue()) === 'Un texto sin nada');
  await tecla('Escape'); await espera(120);
  ok('Esc avisa antes de perderlo', (await dialogo.count()) === 1);
  await tecla('Escape');
  await ok('y al segundo cierra', async () => (await dialogo.count()) === 0);

  await escribir('jn14:1'); await espera(80); await tecla('Enter');
  ok('sale lo pegado, con su sigla', await llega(/barca azul.*Juan 14:1.*RVR 95/), await ve());
  await tecla('ArrowDown');
  ok('y el que sigue', await llega(/remos.*RVR 95/), await ve());
  await tecla('ArrowDown');
  ok('el que no se pegó, de la de siempre', await llega(/Juan 14:3.*1909/), await ve());
  await escribir('faro inventado'); await espera(120);
  await ok('se encuentra por sus palabras', async () => /Salmos? 23:1/.test(await p.locator('[role=option]').first().innerText()));
  await tecla('Escape');

  // Quitar uno.
  await abrirPegados();
  await dialogo.getByRole('button', { name: 'Quitar Juan 14:2' }).click();
  await ok('se quita', async () => (await dialogo.locator('li').count()) === 2 && !/remos/.test(archivo()));
  await tecla('Escape');

  // La puesta de sol.
  const sol = async () => { await p.getByRole('button', { name: /^Agregar a / }).first().click(); await p.getByRole('menuitem', { name: 'Puesta de sol' }).click(); };
  await sol();
  const agregar = dialogo.getByRole('button', { name: 'Agregar', exact: true });
  await dialogo.getByLabel('Ciudad').fill('Un lugar que no existe'); await espera(150);
  ok('sin lugar no se agrega', await agregar.isDisabled());
  await dialogo.getByLabel('Ciudad').fill('tegucigalpa');
  await ok('dice las dos horas', async () => /Viernes \d+ de .+: \d+:\d\d\s+Sábado \d+ de .+: \d+:\d\d/.test(await dialogo.innerText()), () => dialogo.innerText());
  await agregar.click();
  await ok('queda en el programa', async () => (await p.locator('[data-titulo="Puesta de sol"]').count()) === 1);
  ok('y nada salió', await llega(/Juan 14:3/), await ve());
  await p.locator('[data-titulo="Puesta de sol"]').dblclick(); await espera(650); await tecla('Enter');
  ok('la iglesia ve de qué es la hora', await llega(/Puesta de sol Viernes .+ Sábado/), await ve());
  await sol();
  await ok('recuerda la ciudad', async () => /Tegucigalpa/.test(await dialogo.getByLabel('Ciudad').inputValue()));
  await tecla('Escape');

  // La Biblia en español de hoy, sin pegar nada.
  await escribir('ap 14:12'); await espera(80); await tecla('Enter');
  ok('con la de siempre', await llega(/Aquí está la paciencia.*1909/), await ve());
  const conLaDeSiempre = await ve();
  const version = async (cual) => { await p.getByRole('button', { name: /^Fondo: / }).click(); await p.getByRole('menuitemcheckbox', { name: cual, exact: true }).click(); };
  await version('Biblia en Español Sencillo');
  await ok('avisa cuál quedó', async () => /Ahora la primera versión es Biblia en Español Sencillo/.test(await p.locator('body').innerText()));
  ok('elegirla no cambia lo que se ve', (await ve()) === conLaDeSiempre, await ve());
  await escribir('ap 14:12'); await espera(80); await tecla('Enter');
  ok('sale en el español de hoy', await llega(/perseverancia de los santos.*Biblia en Español Sencillo/), await ve());
  await espera(900);
  const segunda = () => { try { return fs.readFileSync(path.join(c.carpeta, 'segunda.txt'), 'utf8'); } catch { return ''; } };
  await ok('se recuerda para la próxima vez', () => /incluida:sencilla\s+primera/.test(segunda()), segunda);
  await version('Reina-Valera 1909');
  await escribir('ap 14:12'); await espera(80); await tecla('Enter');
  ok('y se vuelve con un clic', await llega(/Aquí está la paciencia.*1909/), await ve());

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
