// Usa la app nueva entera en un Chrome, varias pruebas a la vez. Antes hace
// falta `pnpm navegador` y el ejemplo `navegador` compilado; `cargo xtask check`
// hace todo. Con nombres, corre solo esas: `node pruebas/todas.cjs culto medios`.
// Como una máquina lenta: `VERSEBEAM_FRENO=6 VERSEBEAM_LENTA=20`. El procesador
// va seis veces más despacio, y cada pedido tarda 20 ms más.
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { medios } = require('./medios.cjs');

const hay = fs.readdirSync(__dirname).filter((f) => /^app-.*\.cjs$/.test(f)).map((f) => f.slice(4, -4));
const pedidas = process.argv.slice(2);
const cola = hay.filter((x) => !pedidas.length || pedidas.includes(x));
let mal = 0;

const una = (nombre) => new Promise((listo) => {
  let salida = '';
  const p = spawn(process.execPath, [path.join(__dirname, `app-${nombre}.cjs`)]);
  const corta = setTimeout(() => { salida += `${nombre}: no terminó en dos minutos\n`; p.kill(); }, 120_000);
  for (const s of [p.stdout, p.stderr]) s.on('data', (d) => (salida += d));
  p.on('close', (codigo) => { clearTimeout(corta); if (codigo !== 0) mal++; process.stdout.write(salida); listo(); });
});

(async () => {
  // Una sola vez y antes: si no, se pisan al hacerlos.
  await medios();
  const manos = Array.from({ length: 4 }, async () => { while (cola.length) await una(cola.shift()); });
  await Promise.all(manos);
  process.exit(mal ? 1 : 0);
})();
