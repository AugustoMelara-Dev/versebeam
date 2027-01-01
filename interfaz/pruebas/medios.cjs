// Archivos inventados para las pruebas: nada de nadie. Se hacen una vez y
// quedan en `target/medios-de-prueba`.
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('playwright');

const RAIZ = path.join(__dirname, '../..');
const CARPETA = path.join(RAIZ, 'target/medios-de-prueba');

/** Un tono suave en WAV. */
function wav(segundos, hz = 220) {
  const n = 8000 * segundos;
  const b = Buffer.alloc(44 + n * 2);
  b.write('RIFF', 0); b.writeUInt32LE(36 + n * 2, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22);
  b.writeUInt32LE(8000, 24); b.writeUInt32LE(16000, 28); b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(n * 2, 40);
  for (let i = 0; i < n; i++) b.writeInt16LE(Math.round(1500 * Math.sin((2 * Math.PI * hz * i) / 8000)), 44 + i * 2);
  return b;
}

/** El ffmpeg que trae Playwright: hace WebM. */
function ffmpeg() {
  const casa = require('node:os').homedir();
  const suya = { win32: 'AppData/Local', darwin: 'Library/Caches' }[process.platform] ?? '.cache';
  const dir = process.env.PLAYWRIGHT_BROWSERS_PATH ?? path.join(casa, suya, 'ms-playwright');
  const d = fs.readdirSync(dir).find((x) => x.startsWith('ffmpeg-'));
  const f = path.join(dir, d, fs.readdirSync(path.join(dir, d)).find((x) => x.startsWith('ffmpeg-') || x === 'ffmpeg'));
  return f;
}

async function medios() {
  const en = (n) => path.join(CARPETA, n);
  const m = {
    video: en('Informativo.webm'), corto: en('Corto.webm'), roto: en('Roto.mp4'), audio: en('Llamado.wav'), imagen: en('Cartel.png'),
    pdf: en('Sermon.pdf'), logo: en('logo.png'), himnario: en('himnario'), cancion: en('Cancion de prueba.txt'), biblia: en('biblia.txt'), programa: en('Notas.xyz'),
    sinImagen: en('Sin imagen.webm'), diapositivas: en('Sermón.pptx'), viejo: en('Bautismo.avi'),
  };
  if (fs.existsSync(en('hecho2'))) return m;
  fs.mkdirSync(m.himnario, { recursive: true });
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: 640, height: 360 } });
  const fotos = [];
  for (let i = 0; i < 60; i++) {
    await p.setContent(`<body style="margin:0;background:hsl(${i * 6} 45% 28%);color:#fff;font:600 120px sans-serif;display:grid;place-items:center;height:100vh">${i}`);
    fotos.push(await p.screenshot({ type: 'jpeg', quality: 90 }));
  }
  const video = (cuantas, salida) => execFileSync(ffmpeg(), ['-y', '-f', 'image2pipe', '-c:v', 'mjpeg', '-r', '1', '-i', 'pipe:0', '-c:v', 'libvpx', '-r', '10', '-b:v', '300k', salida], { input: Buffer.concat(fotos.slice(0, cuantas)), stdio: ['pipe', 'ignore', 'ignore'] });
  video(60, m.video);
  video(3, m.corto);
  await p.setContent('<body style="margin:0;background:#7a3b1d;color:#fff;font:600 60px sans-serif;display:grid;place-items:center;height:100vh">Un cartel inventado');
  fs.writeFileSync(m.imagen, await p.screenshot());
  await p.setContent('<body style="margin:0;background:transparent"><div style="width:200px;height:200px;border-radius:50%;background:#1ec8f0">');
  fs.writeFileSync(m.logo, await p.screenshot({ omitBackground: true, clip: { x: 0, y: 0, width: 200, height: 200 } }));
  await p.setContent([1, 2, 3].map((n) => `<h1 style="page-break-after:always;font:600 90px sans-serif">Hoja ${n}</h1>`).join(''));
  await p.pdf({ path: m.pdf, width: '1280px', height: '720px', pageRanges: '1-3' });
  await b.close();
  fs.writeFileSync(m.roto, 'esto no es un video');
  fs.writeFileSync(m.programa, 'nada');
  fs.writeFileSync(m.diapositivas, 'nada');
  fs.writeFileSync(m.viejo, 'nada');
  // Como un MP4 en HEVC donde no hay con qué abrirlo: suena y no se ve.
  fs.writeFileSync(m.sinImagen, wav(5));
  fs.writeFileSync(m.audio, wav(30));
  const himno = (n, nombre, letra, codificacion = 'utf8') => fs.writeFileSync(path.join(m.himnario, `${n} ${nombre}.txt`), letra, codificacion);
  himno('001', 'Canten los montes', 'Canten los montes la luz del alba\ny el valle la reciba.\n\nCoro\nLuz, luz en la mañana.\n\nCante la tierra sus campos verdes\ny el río que camina.');
  himno('331', 'Firmes en la ribera', 'Firmes en la ribera\nesperamos el día.\n\nCoro\nVendrá, vendrá la aurora.\n\nFirmes sobre la roca\nque el agua no movía.');
  // Una letra guardada por un Windows viejo.
  himno('002', 'Corazón en camino', 'Corazón, camina;\nla canción es tuya.', 'latin1');
  for (const n of ['001', '331', '005']) fs.writeFileSync(path.join(m.himnario, `${n}.wav`), wav(20, 200 + Number(n) / 5));
  fs.writeFileSync(m.cancion, 'Una canción de prueba\ncon dos renglones\n\nY otra estrofa\npara pasar');
  fs.writeFileSync(m.biblia, '#nombre: Biblia inventada\nJuan 3:16\tUna frase inventada para probar dos versiones.\nJuan 3:17\tOtra frase inventada.\n');
  fs.writeFileSync(en('hecho2'), '');
  return m;
}

module.exports = { medios };
if (require.main === module) medios().then((m) => console.log(m));
