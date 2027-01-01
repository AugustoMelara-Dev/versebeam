// Las pantallas de la app, para mirarlas y para la documentación.
//   node interfaz/pruebas/capturas.cjs carpeta [1366x768]
// `app-contraste.cjs` hace el mismo recorrido.
const fs = require('node:fs');
const path = require('node:path');
const { devices } = require('playwright');
const { abrir } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

/** Pasa por las pantallas de un sábado y llama a `mirar(nombre, página)` en cada una. */
async function recorrer(mirar, tam = [1366, 768]) {
  const m = await medios();
  const guia = await abrir({ guia: true, tam });
  const c = await abrir({ pantallas: 'tres', tam });
  const { panel: p, tecla, escribir, espera, proyeccion: q } = c;
  const foto = async (n, pag = p) => { await espera(450); await mirar(n, pag); };
  const menu = async (que) => { await p.getByRole('button', { name: 'Menú' }).click(); await p.getByRole('menuitem', { name: que }).click(); await espera(150); };
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const agrega = async (s, que) => { await p.locator('[data-seccion]').nth(s).getByRole('button', { name: /^Agregar a/ }).click(); await p.getByRole('menuitem', { name: que }).click(); await espera(150); };
  await foto('guia', guia.panel);
  await guia.cerrar();
  await foto('vacio');

  await menu('Ajustes');
  await p.getByRole('dialog').getByLabel('Nombre de la iglesia').fill('Iglesia del Valle');
  await p.getByRole('dialog').getByLabel('Ciudad o lema').fill('Un lugar para volver');
  await foto('ajustes');
  await p.getByRole('dialog').getByRole('button', { name: /Himnario/ }).click();
  await c.elegira(m.himnario);
  await p.getByRole('dialog').getByRole('button', { name: /[Ee]legir/ }).first().click();
  await p.getByText('3 letras, 3 audios y 0 videos', { exact: true }).waitFor();
  await foto('ajustes-himnario');
  await tecla('Escape');
  await p.getByRole('dialog').waitFor({ state: 'hidden' });

  const suma = async (s, x) => { await escribir(x); await espera(120); await p.locator('[role=option], [data-buscador]').first().waitFor(); await tecla('Control+l'); await espera(120); };
  await agrega(0, 'Cuenta regresiva');
  await p.getByLabel('Nombre en el programa').fill('Ya empezamos').catch(() => {});
  await p.getByRole('dialog').getByRole('button', { name: 'Agregar' }).click();
  await agrega(0, 'Pegar');
  await p.getByRole('dialog').getByRole('textbox').fill('Himno 1\nJuan 14:1-3');
  await foto('pegar');
  await tecla('Control+Enter');
  await c.elegira(m.video);
  await agrega(0, 'Video, audio, imagen o PDF'); await fila('Informativo').waitFor();
  await agrega(1, 'Pegar');
  await p.getByRole('dialog').getByRole('textbox').fill('Himno 331\nSalmos 23\nIsaías 40:31\nApocalipsis 14:12');
  await tecla('Control+Enter');
  await c.elegira(m.pdf, m.imagen, m.audio);
  await agrega(1, 'Video, audio, imagen o PDF'); await fila('Sermon').waitFor();
  await foto('preparado');

  await escribir('ap 14:12'); await espera(150); await tecla('Enter');
  await fila('Firmes en la ribera').click();
  await foto('vivo');
  await foto('proyeccion', q);
  await escribir('no se turbe vuestro corazon');
  await foto('buscar');
  await tecla('Escape');
  await tecla('F7'); await foto('canciones');
  await tecla('F3'); await foto('biblia'); await tecla('F4'); await foto('himnos'); await tecla('F7');
  await escribir('h302'); await espera(150); await tecla('Enter'); await espera(700); await tecla('ArrowDown'); await tecla('ArrowDown');
  await foto('himno');
  await fila('Informativo').click(); await espera(800); await tecla('Enter'); await espera(1800);
  await foto('video');
  await tecla('F8'); await foto('negro');
  await tecla('F1'); await foto('teclas'); await tecla('Escape');

  await menu('Celular');
  const d = p.getByRole('dialog');
  await d.getByRole('switch').click(); await d.locator('[data-pin]').waitFor();
  await foto('celular-panel');
  const pin = await d.locator('[data-pin]').textContent();
  const dir = `http://${(await d.textContent()).match(/127\.0\.0\.1:\d{4,5}/)[0]}`;
  await tecla('Escape');
  await menu('Pantalla de la plataforma'); await foto('plataforma-panel'); await tecla('Escape');
  await escribir('jn 14:1'); await espera(150); await tecla('Enter');
  const otro = await c.navegador.newContext({ ...devices['iPhone 13'], locale: 'es-AR' });
  const t = await otro.newPage();
  await t.goto(dir); await t.locator('#pin').fill(pin); await t.locator('section button').first().waitFor();
  await foto('celular', t);
  const v = await otro.newPage();
  await v.setViewportSize({ width: 1024, height: 600 });
  await v.goto(`${dir}/plataforma`); await espera(400);
  await foto('plataforma', v);
  await c.cerrar();
  return c.errores;
}

module.exports = { recorrer };

if (require.main === module) (async () => {
  const carpeta = process.argv[2] ?? path.join(__dirname, '../../target/capturas-app');
  const tam = (process.argv[3] ?? '1366x768').split('x').map(Number);
  fs.mkdirSync(carpeta, { recursive: true });
  const errores = await recorrer((n, pag) => pag.screenshot({ path: path.join(carpeta, `${n}-${tam[0]}.png`) }), tam);
  if (errores.length) console.log(errores.join('\n'));
})();
