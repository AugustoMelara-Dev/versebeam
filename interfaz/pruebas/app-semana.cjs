// El material de la semana: lo bajado se propone, y entra solo lo elegido.
const fs = require('node:fs');
const path = require('node:path');
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

(async () => {
  const m = await medios();
  const { ok, fin } = cuenta('semana');
  const sabado = new Date();
  sabado.setDate(sabado.getDate() + ((6 - sabado.getDay() + 7) % 7));
  const dd = (n) => String(n).padStart(2, '0');
  const dice = (d) => `${dd(d.getDate())}-${dd(d.getMonth() + 1)}-${d.getFullYear()}`;
  const otro = new Date(sabado);
  otro.setDate(otro.getDate() - 7);
  /** Un archivo que terminó de bajarse hace un rato. */
  const bajar = (carpeta, de, nombre, dias = 0) => {
    const r = path.join(carpeta, 'descargas', nombre);
    fs.mkdirSync(path.dirname(r), { recursive: true });
    fs.copyFileSync(de, r);
    const cuando = Date.now() / 1000 - 60 - dias * 86400;
    fs.utimesSync(r, cuando, cuando);
    return r;
  };
  const c = await abrir({
    antes: (d) => {
      bajar(d, m.video, `Informativo Misionero ${dice(sabado)}.webm`);
      bajar(d, m.video, `Informativo Misionero ${dice(otro)}.webm`);
      bajar(d, m.corto, 'Probad y Ved.webm', 2);
      bajar(d, m.imagen, 'cartel de jovenes.png');
      bajar(d, m.video, 'Informativo Misionero.webm', 20);
    },
  });
  const p = c.panel;
  const aviso = p.getByRole('button', { name: /^Material de la semana/ });
  const d = p.getByRole('dialog');
  const filas = (k) => p.locator('[data-seccion]').nth(k).locator('[data-fila]').allTextContents();

  await aviso.waitFor();
  await ok('dice cuántas cosas reconoció', async () => /2$/.test(await aviso.textContent()), async () => await aviso.textContent());
  ok('no agregó nada solo', !(await p.locator('[data-fila]').count()));
  await aviso.click();
  const casillas = d.getByRole('checkbox');
  await ok('ofrece lo de esta semana y lo nuevo', async () => await casillas.count() === 3, async () => await casillas.allTextContents());
  ok('lo de otro sábado no está', !(await d.textContent()).includes(dice(otro)));
  ok('dice por qué', /El nombre dice esta semana/.test(await d.textContent()) && /hace 2 días/.test(await d.textContent()));
  const marcadas = await casillas.evaluateAll((x) => x.map((e) => e.ariaChecked).join());
  ok('lo reconocido viene marcado, lo demás no', marcadas === 'true,true,false', marcadas);
  await c.tecla('Enter');
  ok('con el cuadro abierto Enter no manda nada', await c.ve() === 'negro');
  if (process.env.FOTO) await p.screenshot({ path: process.env.FOTO });

  // El cartel también, y a la escuela sabática.
  await casillas.nth(2).click();
  await d.getByRole('button', { name: /^Dónde va cartel/ }).click();
  await p.getByRole('menuitemradio', { name: 'Escuela Sabática' }).or(p.getByRole('menuitemcheckbox', { name: 'Escuela Sabática' })).or(p.getByRole('menuitem', { name: 'Escuela Sabática' })).first().click();
  await d.getByRole('button', { name: 'Agregar 3' }).click();
  await d.waitFor({ state: 'detached' });
  await ok('cada cosa en su sección', async () => /Informativo/.test((await filas(0))[0]) && /cartel/.test((await filas(0))[1]) && /Probad/.test((await filas(1))[0]), async () => JSON.stringify([await filas(0), await filas(1)]));
  ok('el proyector sigue en negro', await c.ve() === 'negro');
  await ok('ya no avisa', async () => !(await aviso.count()));
  await c.tecla('Control+z');
  await p.waitForFunction(() => !document.querySelector('[data-fila]'));
  ok('se deshace de una vez', true);
  ok('y no vuelve a insistir', !(await aviso.count()));

  // Llegó otra cosa: se ve al abrirlo desde «Agregar».
  bajar(c.carpeta, m.pdf, 'Repaso de la leccion.pdf');
  await p.getByRole('button', { name: 'Agregar', exact: true }).click();
  await p.getByRole('menuitem', { name: 'Material de la semana' }).click();
  await d.getByText('Repaso de la leccion').first().waitFor();
  ok('lo recién bajado aparece al abrir', true);
  await c.tecla('Escape');
  await ok('de lo nuevo sí avisa', async () => /1$/.test(await aviso.textContent()));
  await p.getByRole('button', { name: 'Ahora no' }).click();
  await aviso.waitFor({ state: 'detached' });
  await c.escribir('repaso');
  await p.getByRole('option').or(p.locator('[data-hallado]')).first().waitFor();
  await ok('el buscador también lo encuentra', async () => /Repaso de la leccion/.test(await p.getByRole('listbox').textContent()));
  await c.tecla('Escape');

  // Otra carpeta, y de vuelta a la de siempre.
  const otra = path.join(c.carpeta, 'descargas/usb');
  bajar(c.carpeta, m.video, 'usb/Informativo del USB.webm');
  await c.elegira(otra);
  await p.getByRole('button', { name: 'Agregar', exact: true }).click();
  await p.getByRole('menuitem', { name: 'Material de la semana' }).click();
  await d.getByRole('button', { name: 'Elegir otra carpeta' }).click();
  await d.getByText('Informativo del USB').first().waitFor();
  await ok('busca en la carpeta elegida', async () => await casillas.count() === 1);
  await c.espera(400);
  await ok('la carpeta se guarda', async () => fs.readFileSync(path.join(c.carpeta, 'opciones.txt'), 'utf8').includes(otra));
  await d.getByRole('button', { name: 'Volver a Descargas' }).click();
  await d.getByText('Probad y Ved').first().waitFor();
  ok('y vuelve a Descargas', true);
  ok('sin errores en las páginas', !c.errores.length, c.errores.join('\n'));
  await c.cerrar();
  process.exit(fin() ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(1); });
