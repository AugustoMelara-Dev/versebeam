// El programa del culto: sumar, ordenar, corregir, guardar y abrir.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async () => {
  const { ok, fin } = cuenta('programa');
  const m = await medios();
  const c = await abrir();
  const { panel: p, tecla, escribir, llega, ve, espera } = c;
  const filas = () => p.locator('[data-fila]').evaluateAll((f) => f.map((x) => x.dataset.titulo).join('|'));
  const es = async (que, r) => { for (let i = 0; i < 40; i++) { if (r.test(await filas())) return ok(que, true); await espera(25); } ok(que, false, await filas()); };
  const fila = (n) => p.locator('[data-fila]', { hasText: n }).first();
  const seccion = (n) => p.locator('[data-seccion]').nth(n);

  for (const x of ['jn316', 'sal231', 'gn1 1']) { await escribir(x); await espera(60); await tecla('Control+l', 'Escape'); }
  await es('Ctrl L suma al programa', /^Juan 3:16\|Salmos? 23:1\|Génesis 1:1$/);
  ok('sumar no manda', (await ve()) === 'negro');

  // Una tecla apretada de más deshace uno solo, y Rehacer lo trae.
  const mantener = async (...teclas) => {
    for (const t of teclas.slice(0, -1)) await p.keyboard.down(t);
    for (let i = 0; i < 20; i++) { await p.keyboard.down(teclas.at(-1)); await espera(30); }
    for (const t of teclas) await p.keyboard.up(t);
    await espera(150);
  };
  const tres = /^Juan 3:16\|Salmos? 23:1\|Génesis 1:1$/;
  await mantener('Control', 'z');
  await es('Ctrl Z apretada deshace un cambio solo', /^Juan 3:16\|Salmos? 23:1$/);
  await tecla('Control+z');
  await es('soltarla y apretar otra vez deshace otro', /^Juan 3:16$/);
  await mantener('Control', 'y');
  await es('Ctrl Y apretada rehace uno solo', /^Juan 3:16\|Salmos? 23:1$/);
  await tecla('Control+Shift+Z');
  await es('Ctrl Shift Z también rehace', tres);
  // Lo escrito lo corrige el navegador, con las teclas del sistema donde corre.
  const mac = process.platform === 'darwin';
  const [des, re] = mac ? [['Meta', 'z'], ['Meta', 'Shift', 'z']] : [['Control', 'z'], ['Control', 'y']];
  const vacio = () => p.locator('[data-buscador]').inputValue().then((v) => v === '');
  await escribir('jn15'); await espera(80);
  await mantener(...des);
  await es('sobre lo escrito no toca el programa', tres);
  await ok('y borra lo escrito', vacio);
  // El navegador junta las letras según lo rápido que se escribió: puede traerlas de a partes.
  await mantener(...re);
  await ok('Ctrl Y trae lo escrito', async () => (await p.locator('[data-buscador]').inputValue()) === 'jn15', () => p.locator('[data-buscador]').inputValue());
  // Sin nada más que rehacer en lo escrito, vuelve a ser del programa.
  await mantener(...des); await ok('y Ctrl Z lo borra otra vez', vacio); await tecla('Control+z');
  await es('vacío, Ctrl Z sigue con el programa', /^Juan 3:16\|Salmos? 23:1$/);
  await tecla('Control+y');
  await es('y Ctrl Y lo rehace', tres);
  ok('sin traer lo escrito', await vacio());
  await tecla('Control+z');
  await escribir('jn15'); await espera(80); await tecla(des.join('+'), 'Escape');
  await ok('Esc borra lo que quedaba', vacio); await tecla('Control+y');
  await es('después de otra tecla, Ctrl Y es del programa', tres);

  // Arrastrar con el mouse.
  const arrastrar = async (de, a, abajo = false) => {
    const [x, y] = [await de.boundingBox(), await a.boundingBox()];
    await p.mouse.move(x.x + 60, x.y + 18); await p.mouse.down();
    await p.mouse.move(x.x + 70, x.y + 26); await p.mouse.move(y.x + 60, y.y + (abajo ? y.height - 3 : 4), { steps: 6 });
    await p.mouse.up();
  };
  await arrastrar(fila('Génesis'), fila('Juan'));
  await es('arrastrar cambia el orden', /^Génesis 1:1\|Juan 3:16\|Salmos? 23:1$/);
  ok('arrastrar no deja nada listo', (await p.getByText('Nada listo').count()) === 1);
  await arrastrar(fila('Juan'), seccion(0), true);
  await espera(150);
  await ok('arrastrar a otra sección', async () => /Juan 3:16/.test(await seccion(0).innerText()));
  await tecla('Control+z');
  await espera(150);
  await ok('Ctrl Z lo devuelve', async () => !/Juan 3:16/.test(await seccion(0).innerText()));

  // Con el teclado.
  await fila('Salmo').focus();
  await tecla('Alt+ArrowUp');
  await es('Alt ↑ mueve la fila', /^Génesis 1:1\|Salmos? 23:1\|Juan 3:16$/);
  await espera(80);
  await ok('y sigue con el foco', async () => await p.evaluate(() => /Salmo/.test(document.activeElement.dataset.titulo ?? '')));
  await tecla('Alt+ArrowUp', 'Alt+ArrowUp');
  await espera(150);
  await ok('también pasa a la otra sección', async () => /Salmo/.test(await seccion(0).innerText()));
  await ok('con el foco', async () => await p.evaluate(() => /Salmo/.test(document.activeElement.dataset.titulo ?? '')));
  await tecla('Enter'); await c.atendido();
  await espera(600);
  ok('Enter en una fila la deja lista, sin mandarla', (await ve()) === 'negro');
  await tecla('Enter');
  ok('y otra vez Enter la manda', await llega(/Salmos? 23:1/), await ve());
  await tecla('Control+ArrowDown'); await espera(600); await tecla('Enter');
  ok('Ctrl ↓ y Enter: lo que sigue', await llega(/Génesis 1:1/), await ve());
  await fila('Génesis').focus();
  await tecla('Delete');
  await es('Supr quita', /^Salmos? 23:1\|Juan 3:16$/);
  ok('quitarlo no lo saca del proyector', /Génesis 1:1/.test(await ve()));
  await p.getByRole('button', { name: 'Deshacer' }).click();
  await es('Deshacer lo trae', /Génesis 1:1/);

  // Sumar desde el menú de una sección.
  const sumar = async (s, que) => { await seccion(s).getByRole('button', { name: /^Agregar a/ }).click(); await p.getByRole('menuitem', { name: que }).click(); };
  await sumar(1, 'Bienvenida o anuncio');
  await p.getByLabel('Nombre en el programa').fill('Bienvenida');
  await p.getByLabel('Lo que lee la iglesia').fill('Bienvenidos a la casa\n\nSegunda pantalla');
  await tecla('Control+Enter');
  await es('una bienvenida entra al programa', /Bienvenida/);
  await espera(200);
  await ok('y el cuadro se cierra', async () => (await p.getByRole('dialog').count()) === 0);
  await fila('Bienvenida').click(); await espera(600); await tecla('Enter');
  ok('sale en el proyector', await llega(/Bienvenidos a la casa/), await ve());
  await tecla('ArrowDown');
  ok('con su segunda pantalla', await llega(/Segunda pantalla/), await ve());
  await fila('Bienvenida').hover();
  await fila('Bienvenida').getByRole('button', { name: 'Corregir' }).click();
  await ok('se puede corregir', async () => /Bienvenidos a la casa/.test(await p.getByLabel('Lo que lee la iglesia').inputValue()));
  await p.getByLabel('Lo que lee la iglesia').fill('Bienvenidos otra vez\n\nOtra pantalla');
  await p.getByRole('button', { name: 'Guardar' }).click(); await espera(200);
  ok('corregir no cambia el proyector', /Segunda pantalla/.test(await ve()));
  await ok('y lo dice', async () => (await p.getByText('En el proyector sigue el de antes').count()) > 0);
  const pagina = p.locator('[data-i]');
  await ok('la página muestra el corregido, y no dice que está en vivo', async () => {
    const t = await pagina.allInnerTexts();
    return t.some((x) => /Bienvenidos otra vez/.test(x)) && !t.some((x) => /En vivo|En negro/.test(x));
  }, async () => (await pagina.allInnerTexts()).join('|'));

  // Dos Enter al guardar un cuadro: el segundo no manda lo que había quedado listo.
  await fila('Salmo').click(); await espera(600);
  await sumar(1, 'Momento: oración, sermón, ofrenda');
  await p.getByLabel('Qué es').fill('Oración');
  await tecla('Enter', 'Enter'); await c.atendido(); await espera(150);
  await es('el momento entra una vez', /^(?!.*Oración.*Oración).*Oración/);
  ok('un Enter de más al cerrar el cuadro no manda', /Segunda pantalla/.test(await ve()), await ve());
  await espera(600); await tecla('Enter');
  ok('el que sigue, sí', await llega(/Salmos? 23:1/), await ve());

  // Ni al cerrar uno con Enter sobre su botón. Con Esc, el Enter que sigue sí manda.
  await fila('Bienvenida').click(); await espera(600);
  await tecla('F1'); await espera(200);
  await p.getByRole('dialog').getByRole('button', { name: 'Cerrar' }).focus();
  await tecla('Enter'); await espera(100); await tecla('Enter'); await espera(300);
  await ok('Enter en «Cerrar» cierra', async () => (await p.getByRole('dialog').count()) === 0);
  ok('y el de más no manda', /Salmos? 23:1/.test(await ve()), await ve());
  await tecla('F1'); await espera(200);
  await tecla('Escape', 'Enter');
  ok('después de Esc, Enter manda', await llega(/Bienvenidos otra vez/), await ve());

  // Un error no cierra el cuadro ni pierde lo escrito.
  await sumar(1, 'Bienvenida o anuncio');
  await p.getByLabel('Nombre en el programa').fill('Largo');
  await p.getByLabel('Lo que lee la iglesia').fill('palabra '.repeat(200));
  await p.getByRole('dialog').getByRole('button', { name: 'Agregar' }).click(); await espera(250);
  await ok('un texto muy largo lo dice en el cuadro', async () => /hasta 600/.test(await p.getByRole('dialog').innerText()));
  ok('y no se pierde', (await p.getByLabel('Lo que lee la iglesia').inputValue()).length > 1000);
  await tecla('Escape'); await espera(100);
  ok('ni con un Esc de costumbre', (await p.getByLabel('Lo que lee la iglesia').inputValue()).length > 1000);
  await tecla('Escape'); await espera(150);

  await sumar(1, 'Cuenta regresiva');
  await p.getByRole('radio', { name: 'En unos minutos' }).click();
  await p.getByLabel('Cuántos minutos').fill('3');
  await p.getByRole('dialog').getByRole('button', { name: 'Agregar' }).click();
  await es('una cuenta regresiva', /Empezamos en/);
  await fila('Empezamos en').click(); await espera(600); await tecla('Enter');
  ok('cuenta en el proyector', await llega(/Empezamos en (3:00|2:5\d)/), await ve());
  const antes = await ve(); await espera(1200);
  await ok('y corre', async () => (await ve()) !== antes);

  await sumar(0, 'Pegar citas');
  await p.getByLabel('El texto').fill('Hermano, mañana leo Romanos 8:28 y después Mateo 5:3-5. Bendiciones');
  await p.getByRole('dialog').getByRole('button', { name: 'Agregar' }).click();
  await es('pegar las citas del sermón', /Romanos 8:28\|.*Mateo 5:3-5/);
  await ok('van a esa sección', async () => /Romanos 8:28/.test(await seccion(0).innerText()));

  // Secciones.
  await p.locator('aside').first().getByRole('button', { name: 'Agregar', exact: true }).click();
  await p.getByRole('menuitem', { name: 'Sección nueva' }).click();
  await p.getByLabel('Nombre', { exact: true }).fill('Culto de jóvenes'); await tecla('Enter'); await espera(200);
  await ok('una sección nueva', async () => (await p.locator('[data-seccion]').count()) === 3);
  await p.getByRole('button', { name: 'Opciones de Culto de jóvenes' }).click();
  await p.getByRole('menuitem', { name: 'Cambiar nombre y hora' }).click();
  await p.getByLabel('Hora (opcional)').fill('16:00'); await tecla('Enter'); await espera(200);
  await ok('con su hora', async () => /Culto de jóvenes\s*16:00/.test(await seccion(2).innerText()));
  await p.getByRole('button', { name: 'Opciones de Culto de jóvenes' }).click();
  await p.getByRole('menuitem', { name: 'Subir la sección' }).click(); await espera(200);
  await ok('cambia de lugar', async () => /jóvenes/.test(await seccion(1).innerText()));

  // Guardar, vaciar, abrir.
  const opciones = async (que) => { await p.getByRole('button', { name: 'Opciones del programa' }).click(); await p.getByRole('menuitem', { name: que }).click(); };
  const todo = await filas();
  await opciones('Guardar con un nombre');
  await p.getByLabel('Nombre', { exact: true }).fill('Sábado de prueba'); await tecla('Enter'); await espera(300);
  await opciones('Vaciar el programa');
  await es('vaciar', /^$/);
  await opciones('Abrir otro programa');
  await p.getByRole('dialog').getByText('Sábado de prueba').click();
  await espera(300);
  await ok('abrir lo trae igual', async () => (await filas()) === todo, async () => `${todo}\n${await filas()}`);

  // El archivo no puede llamarse «9/1»: igual pregunta antes de reemplazarlo.
  await opciones('Guardar con un nombre');
  await p.getByLabel('Nombre', { exact: true }).fill('Jóvenes 9/1'); await tecla('Enter'); await espera(300);
  await ok('guardado', async () => (await p.getByRole('dialog').count()) === 0);
  await opciones('Guardar con un nombre');
  await p.getByLabel('Nombre', { exact: true }).fill('Jóvenes 9/1'); await tecla('Enter', 'Enter'); await espera(300);
  await ok('con el mismo nombre avisa cuál es', async () => /Ya hay un programa «Jóvenes 9 1»/.test(await p.getByRole('dialog').innerText()));
  await espera(300);
  await p.getByRole('dialog').getByRole('button', { name: 'Reemplazar' }).click(); await espera(300);
  await ok('y con «Reemplazar» lo guarda', async () => (await p.getByRole('dialog').count()) === 0);

  // Archivos.
  await c.elegira(m.video, m.imagen, m.programa);
  await sumar(0, 'Video, audio, imagen o PDF');
  await es('archivos desde el diálogo', /Informativo\|Cartel/);
  await p.waitForFunction(() => /1:00/.test(document.querySelector('[data-titulo="Informativo"]').innerText), null, { timeout: 4000 }).catch(() => {});
  await ok('dice cuánto dura el video', async () => /1:00/.test(await fila('Informativo').innerText()), async () => await fila('Informativo').innerText());

  // Al abrir de nuevo está todo.
  const queda = await filas(); await espera(700);
  await p.reload(); await p.locator('[data-buscador]').waitFor();
  await ok('sigue al recargar', async () => (await filas()) === queda);

  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0), (e) => { console.error(e); process.exit(1); });
