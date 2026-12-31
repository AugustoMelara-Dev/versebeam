// `versebeam --medir` en un Chrome: la misma medición, sin abrir ventanas. Los
// números son de esta máquina y sin placa de video; los que valen son los de
// una laptop con Windows. Acá se comprueba que mida todo.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

async function medir(ok, tapado) {
  const m = await medios();
  const casa = await abrir({ midiendo: m.video });
  // En una Mac con una sola pantalla la proyección tapa el panel, y una ventana
  // tapada no recibe cuadros.
  if (tapado) await casa.panel.evaluate(() => {
    const deVerdad = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (f) => (document.body.innerText.includes('La proyección está cerrada') ? deVerdad(f) : 0);
  });
  let tabla = '';
  for (let i = 0; i < 90 && !tabla; i++) {
    await casa.espera(1000);
    tabla = await fetch(`${casa.url}/prueba/medicion`).then((r) => r.text());
  }
  console.log(tabla);
  const como = tapado ? 'con el panel tapado, ' : '';
  ok(`${como}termina y da una tabla`, !!tabla);
  ok(`${como}no falta nada`, !!tabla && !/no se midió/.test(tabla), tabla);
  ok(`${como}no hubo errores`, !casa.errores.length, casa.errores.join('\n'));
  await casa.cerrar();
}

module.exports = async function () {
  const { ok, fin } = cuenta('medir');
  for (const tapado of [false, true]) await medir(ok, tapado);
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0));
