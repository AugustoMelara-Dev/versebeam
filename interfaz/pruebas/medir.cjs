// `versebeam --medir` en un Chrome: la misma medición, sin abrir ventanas. Los
// números son de esta máquina y sin placa de video; los que valen son los de
// una laptop con Windows. Acá se comprueba que mida todo.
const { abrir, cuenta } = require('./casa.cjs');
const { medios } = require('./medios.cjs');

module.exports = async function () {
  const { ok, fin } = cuenta('medir');
  const m = await medios();
  const casa = await abrir({ midiendo: m.video });
  let tabla = '';
  for (let i = 0; i < 90 && !tabla; i++) {
    await casa.espera(1000);
    tabla = await fetch(`${casa.url}/prueba/medicion`).then((r) => r.text());
  }
  console.log(tabla);
  ok('termina y da una tabla', !!tabla);
  ok('no falta nada', !!tabla && !/no se midió/.test(tabla), tabla);
  ok('no hubo errores', !casa.errores.length, casa.errores.join('\n'));
  await casa.cerrar();
  return fin();
};
if (require.main === module) module.exports().then((n) => process.exit(n ? 1 : 0));
