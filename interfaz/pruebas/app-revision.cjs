// Lo que encontró quien usó la app sin haberla visto antes.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('revision');
  const m = await medios();
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const seccion = (n) => p.locator('[data-seccion]').nth(n);
  const boton = (n) => p.getByRole('button', { name: n, exact: true });
  const hasta = async (que, f) => { for (let i = 0; i < 60; i++) { if (await f()) return ok(que, true); await espera(25); } ok(que, false); };
  const abrirDesde = async (que) => { await seccion(0).getByRole('button', { name: /^Agregar a/ }).click(); await p.getByRole('menuitem', { name: que }).click(); await p.getByRole('dialog').waitFor(); };

  // Los cuadros abiertos desde un menú se quedan con el foco.
  for (const que of ['Bienvenida o anuncio', 'Cuenta regresiva', 'Pegar']) {
    await abrirDesde(que);
    await espera(250);
    await ok(`«${que}» deja el foco adentro`, () => p.evaluate(() => !!document.activeElement.closest('[role=dialog]')));
    await tecla('Escape');
    await hasta(`y Esc lo cierra si no hay nada escrito (${que})`, async () => !(await p.getByRole('dialog').count()));
  }

  // Sin canciones, el pie sigue abajo.
  await tecla('F7');
  await p.getByText('uno por canción', { exact: false }).waitFor();
  const pie = await p.locator('footer').last().boundingBox();
  ok('sin canciones el pie queda abajo', Math.abs(pie.y + pie.height - p.viewportSize().height) < 2, JSON.stringify(pie));
  await tecla('Escape');

  // Esc por costumbre no se lleva lo escrito.
  await abrirDesde('Bienvenida o anuncio');
  await p.getByLabel('Nombre en el programa').fill('Largo');
  await p.getByLabel('Lo que lee la iglesia').fill(Array.from({ length: 14 }, (_, i) => `Renglón número ${i + 1} del anuncio`).join('\n'));
  await tecla('Escape');
  await espera(150);
  await ok('el primer Esc avisa', async () => (await p.getByRole('dialog').count()) === 1 && /se pierde/.test(await p.getByRole('dialog').innerText()));
  await tecla('Control+Enter');
  await fila('Largo').waitFor();
  await hasta('y se pudo guardar', async () => !(await p.getByRole('dialog').count()));

  // Un anuncio que no entra en una pantalla se puede pasar.
  await fila('Largo').click();
  await tecla('Enter');
  ok('un clic y Enter enseguida lo manda', await llega(/Renglón número 1 /), await ve());
  await hasta('«Siguiente» se puede tocar', () => boton('Siguiente').isEnabled());
  await ok('«Anterior», todavía no', async () => await boton('Anterior').isDisabled());
  await ok('dice en qué parte va', async () => /1 de \d/.test(await p.getByLabel('Proyector', { exact: true }).innerText()));
  for (let i = 0; i < 8 && await boton('Siguiente').isEnabled(); i++) { await boton('Siguiente').click(); await espera(60); }
  ok('llega al final', await llega(/Renglón número 14 /), await ve());
  await ok('y en el final se apaga', async () => await boton('Siguiente').isDisabled() && await boton('Anterior').isEnabled());
  await escribir('ap2221'); await tecla('Enter');
  await llega(/Apocalipsis 22:21/);
  await ok('en el último versículo de la Biblia también', async () => await boton('Siguiente').isDisabled());

  // Sumar varias seguidas: lo próximo que se escribe no se pega a lo anterior.
  await escribir('is 40:31'); await espera(80); await tecla('Control+l'); await fila('Isaías 40:31').waitFor();
  await escribir('is 41:10'); await espera(80);
  await ok('después de Ctrl L se escribe de nuevo', async () => (await p.locator('[data-buscador]').inputValue()) === 'is 41:10', async () => await p.locator('[data-buscador]').inputValue());
  await tecla('Control+l'); await fila('Isaías 41:10').waitFor();
  await tecla('Escape');

  // Quitar varias seguidas con el teclado.
  await abrirDesde('Pegar');
  await p.getByRole('dialog').getByRole('textbox').fill('Leemos Juan 3:16, Salmo 23 y Romanos 8.28; 8:31.\nMarcos 2:3, 5');
  await tecla('Control+Enter');
  await fila('Romanos 8:31').waitFor();
  await ok('lo que no se entendió se dice', async () => /«Marcos 2:3, 5»/.test(await p.locator('body').innerText()));
  // El cuadro, al cerrarse, devuelve el foco; y quien aprieta otra vez ya vio irse la primera.
  await p.getByRole('dialog').waitFor({ state: 'hidden' });
  await fila('Juan 3:16').focus();
  await tecla('Delete'); await fila('Juan 3:16').waitFor({ state: 'detached' });
  await hasta('el foco pasa a la que sigue', () => p.evaluate(() => /Salmos 23/.test(document.activeElement.dataset.titulo ?? '')));
  await tecla('Delete');
  await hasta('Supr dos veces quita dos', async () => !(await fila('Juan 3:16').count()) && !(await fila('Salmos 23').count()));
  await ok('y el foco sigue en la lista', async () => await p.evaluate(() => /Romanos 8:28/.test(document.activeElement.dataset.titulo ?? '')));

  // Un archivo que se borró después de prepararlo no apaga lo que está en vivo.
  const video = path.join(c.carpeta, 'Prestado.webm');
  fs.copyFileSync(m.corto, video);
  await c.elegira(video);
  await seccion(0).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: 'Video, audio, imagen o PDF' }).click();
  await fila('Prestado').waitFor();
  fs.rmSync(video);
  await fila('Prestado').click();
  await hasta('al dejarlo listo avisa', async () => /«Prestado» no está en su lugar/.test(await p.locator('body').innerText()));
  await tecla('Enter');
  await espera(300);
  ok('lo que estaba en vivo sigue', /Apocalipsis 22:21/.test(await ve()), await ve());
  await hasta('la fila dice que no está', async () => /No está/.test(await fila('Prestado').innerText()));

  // Con el himnario a la vista, lo importado se ve.
  await tecla('Shift+F8');
  await boton('Menú').click();
  await p.getByRole('menuitem', { name: 'Ajustes' }).click();
  await p.getByRole('dialog').getByRole('button', { name: /Himnario/ }).click();
  await c.elegira(m.himnario);
  await p.getByRole('button', { name: /^Elegir la carpeta/ }).click();
  await p.getByText('3 letras, 3 audios y 0 videos', { exact: true }).waitFor();
  await tecla('Escape');
  await p.getByRole('dialog').waitFor({ state: 'hidden' });
  // Un aviso de tamaño puede llegar justo cuando la lista se está yendo: lo
  // mira el control de errores del final.
  await p.evaluate(() => {
    const De = window.ResizeObserver;
    window.ResizeObserver = class extends De {
      constructor(f) {
        super(f);
        this.aviso = f;
        this.mira = new MutationObserver(() => this.que && !this.que.isConnected && this.aviso([], this));
        this.mira.observe(document.body, { childList: true, subtree: true });
      }
      observe(que, como) { this.que = que; super.observe(que, como); }
      disconnect() { this.que = null; this.mira.disconnect(); super.disconnect(); }
    };
  });
  await tecla('F4');
  await p.locator('[data-himno="1"]').waitFor();
  await p.locator('[data-himno="1"]').evaluate((x) => x.parentElement.parentElement.parentElement.scrollTo(0, 1e4));
  await p.getByText('Firmes en la ribera').waitFor();
  await tecla('F7');
  await c.elegira(m.cancion);
  await boton('Importar').click();
  await hasta('la canción importada se ve', () => p.getByRole('main').getByText('Cancion de prueba').isVisible().catch(() => false));

  // El + de una sección lleva al buscador, y lo que se busque va ahí.
  await seccion(0).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: 'Versículo, himno o canción' }).click();
  await p.getByText(/Ctrl L lo agrega a/).waitFor();
  await hasta('el + deja escribir en el buscador', () => p.evaluate(() => document.activeElement.hasAttribute('data-buscador')));
  await p.keyboard.type('juan 1 1');
  await tecla('Control+l');
  await seccion(0).locator('[data-fila]', { hasText: 'Juan 1:1' }).waitFor();
  ok('y va a esa sección', true);

  // Un archivo dañado se dice al elegirlo, con la causa, sin cortar lo que está.
  await escribir('jn316'); await tecla('Enter');
  await llega(/Porque de tal manera/);
  await c.elegira(m.roto);
  await seccion(0).getByRole('button', { name: /^Agregar a/ }).click();
  await p.getByRole('menuitem', { name: /Video, audio/ }).click();
  await hasta('la fila dice que no abre', async () => /No abre/.test(await fila('Roto').innerText().catch(() => '')));
  await fila('Roto').click();
  await hasta('y elegirlo dice por qué', async () => /No se pudo abrir «Roto»: el archivo está dañado/.test(await p.locator('body').innerText()));
  ok('lo que estaba en vivo sigue ahí', /Porque de tal manera/.test(await ve()), await ve());
  await tecla('Escape');

  // Guardar con un nombre que ya existe no pisa el otro callado.
  const guardar = async (n) => {
    await boton('Opciones del programa').click();
    await p.getByRole('menuitem', { name: 'Guardar con un nombre' }).click();
    await p.getByRole('dialog').getByRole('textbox').fill(n);
  };
  await guardar('Modelo');
  await boton('Guardar').click();
  await p.getByRole('dialog').waitFor({ state: 'hidden' });
  await guardar('modelo ');
  await p.getByText('Ya hay un programa «modelo»').waitFor();
  await ok('avisa que lo reemplaza', async () => await boton('Reemplazar').isVisible() && !(await boton('Guardar').count()));
  await tecla('Escape', 'Escape');

  // La pantalla del panel no se puede elegir, y se nota.
  await boton('Menú').click();
  await p.getByRole('menuitem', { name: 'Ajustes' }).click();
  await p.getByRole('dialog').getByRole('button', { name: /Pantallas/ }).click();
  await ok('la del panel no se ofrece', async () => await p.getByRole('dialog').getByRole('button', { name: /Pantalla 1/ }).isDisabled());
  await tecla('Escape');

  ok('sin errores en las páginas', !c.errores.filter((e) => !/404/.test(e)).length, c.errores.join(' | '));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0));
