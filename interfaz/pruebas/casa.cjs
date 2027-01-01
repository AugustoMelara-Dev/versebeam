// Abre la app de verdad en un Chrome: el servidor de `examples/navegador.rs`,
// con una configuración vacía, y las dos ventanas como dos páginas.
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { chromium } = require('playwright');

const RAIZ = path.join(__dirname, '../..');
const PROGRAMA = process.env.VERSEBEAM_NAVEGADOR ?? path.join(process.env.CARGO_TARGET_DIR ?? path.join(RAIZ, 'target'), 'release/examples/navegador');
// Entre el 20000 y el 30000 Chrome no bloquea ninguno, como hace con el 6000.
// El celular usa 10000 menos: desde 11000, porque Chrome no abre el 10080.
let puertos = 21000 + (process.pid % 2250) * 4;

// A una máquina prestada a veces la paran entera unos segundos. Ese rato no
// corre para nadie, y no es que el programa tarde: no se cuenta. Si lo que se
// traba es el programa o una página, este reloj sigue y la espera se vence.
let parada = 0;
let latido = Date.now();
const latir = () => {
  const ya = Date.now();
  parada += Math.max(0, ya - latido - 250);
  latido = ya;
};
setInterval(latir, 50).unref();
/** Empieza a contar; lo que devuelve dice cuánto pasó con la máquina andando. */
const contar = () => {
  latir();
  const [desde, antes] = [Date.now(), parada];
  return () => { latir(); return Date.now() - desde - (parada - antes); };
};

/** @param {{pantallas?: string, tam?: [number, number], guia?: boolean, programa?: boolean, antes?: (carpeta: string) => void, escala?: number, mac?: boolean, midiendo?: string}} o */
async function abrir(o = {}) {
  const carpeta = fs.mkdtempSync(path.join(os.tmpdir(), 'versebeam-'));
  o.antes?.(carpeta);
  // Sin esto es la primera vez, y sale la guía.
  if (!o.guia && !fs.readdirSync(carpeta).filter((f) => f !== 'descargas').length) fs.writeFileSync(path.join(carpeta, 'preferencias.txt'), '');
  // Nunca las descargas de quien prueba.
  const descargas = path.join(carpeta, 'descargas');
  fs.mkdirSync(descargas, { recursive: true });
  const puerto = puertos++;
  const servidor = spawn(PROGRAMA, [puerto, process.env.VERSEBEAM_PAGINAS ?? path.join(__dirname, '../dist-navegador'), o.pantallas ?? 'dos'].map(String), {
    env: { ...process.env, VERSEBEAM_CONFIG: carpeta, VERSEBEAM_DESCARGAS: descargas, ...(o.midiendo !== undefined && { VERSEBEAM_PREPARAR: o.midiendo }) }, stdio: ['ignore', 'pipe', 'inherit'],
  });
  process.on('exit', () => servidor.kill());
  await new Promise((si, no) => { servidor.stdout.once('data', si); servidor.once('exit', () => no(new Error('el servidor se cerró'))); });
  const url = `http://127.0.0.1:${puerto}`;
  // El mismo permiso que pide la app (casa.rs): un video suena sin un clic antes.
  const navegador = await chromium.launch({ args: ['--autoplay-policy=no-user-gesture-required'] });
  const [width, height] = o.tam ?? [1366, 768];
  const contexto = await navegador.newContext({ viewport: { width, height }, deviceScaleFactor: o.escala ?? 1 });
  if (o.midiendo !== undefined) await contexto.addInitScript('window.MIDIENDO = true');
  // Las teclas de una Mac, donde sea que corra la prueba.
  // Se dice siempre: corridas en una Mac, las demás también son de Windows.
  await contexto.addInitScript(`Object.defineProperty(navigator, 'platform', { value: '${o.mac ? 'MacIntel' : 'Win32'}' })`);
  // Una falla se sabe enseguida.
  contexto.setDefaultTimeout(4000);
  const errores = [];
  // Como en una computadora lenta: cada pedido tarda estos milisegundos más, y
  // las páginas corren con el procesador frenado.
  const freno = Number(process.env.VERSEBEAM_FRENO ?? 0);
  let lenta = Number(process.env.VERSEBEAM_LENTA ?? 0);
  const DEMORA = /\/(ordenar|medir)\//;
  const demorar = async (r) => { await new Promise((s) => setTimeout(s, lenta)); await r.continue(); };
  const nueva = async (ruta, tam) => {
    const p = await contexto.newPage();
    if (lenta) await p.route(DEMORA, demorar);
    if (freno) await (await contexto.newCDPSession(p)).send('Emulation.setCPUThrottlingRate', { rate: freno });
    if (tam) await p.setViewportSize(tam);
    p.on('console', (m) => m.type() === 'error' && errores.push(`${ruta}: ${m.text()}`));
    p.on('pageerror', (e) => errores.push(`${ruta}: ${e.message}`));
    await p.goto(`${url}/${ruta}`, { waitUntil: 'domcontentloaded' });
    return p;
  };
  const proyeccion = await nueva('proyeccion.html', { width: 960, height: 540 });
  const panel = await nueva('index.html');
  // Lo que el panel pidió y todavía no le contestaron.
  const viajan = new Set();
  panel.on('request', (r) => DEMORA.test(r.url()) && viajan.add(r));
  for (const fin of ['requestfinished', 'requestfailed']) panel.on(fin, (r) => viajan.delete(r));
  let demorando = false;
  /** Lo pedido ya se atendió y se ve. En una máquina cargada, seguir antes es
   *  tocar lo que todavía no cambió. */
  const quieto = async () => {
    const fin = Date.now() + 3000;
    for (let seguidas = 0; seguidas < 2 && Date.now() < fin; ) {
      if (viajan.size) { seguidas = 0; await new Promise((r) => setTimeout(r, 5)); continue; }
      await Promise.race([
        panel.evaluate(() => new Promise((r) => requestAnimationFrame(() => r()))).catch(() => {}),
        new Promise((r) => setTimeout(r, 1000)),
      ]);
      seguidas++;
    }
  };
  // Abrir no es lo que se prueba acá: en una máquina cargada tarda más que lo demás.
  await panel.locator('[data-buscador]').waitFor({ timeout: 30_000 });
  // La Biblia se lee aparte. Lo que pasa si se escribe antes lo mira `promesa.rs`.
  for (let i = 0; (await (await fetch(`${url}/prueba/leida`)).text()) !== 'true'; i++) {
    if (i > 400) throw new Error('la Biblia no se leyó en diez segundos');
    await new Promise((r) => setTimeout(r, 25));
  }
  // Vacío, el programa está escondido. Casi todas las pruebas lo usan.
  if (o.programa !== false && !o.guia) {
    const mostrar = panel.locator('header').getByRole('button', { name: /^Programa/ });
    if (await mostrar.count()) await mostrar.click();
    await panel.locator('[data-seccion]').first().waitFor();
  }
  const pedir = (ruta, cuerpo) => fetch(`${url}/${ruta}`, { method: 'POST', body: cuerpo === undefined ? '' : JSON.stringify(cuerpo) });
  const casa = {
    panel, proyeccion, errores, carpeta, descargas, url, nueva, navegador,
    tecla: (...t) => t.reduce((a, x) => a.then(() => panel.keyboard.press(x)), Promise.resolve()),
    escribir: (t) => panel.keyboard.type(t),
    /** Hace algo con cada pedido del panel demorado `ms`. */
    async conDemora(ms, hacer) {
      const antes = lenta;
      lenta = ms;
      if (!antes) await panel.route(DEMORA, demorar);
      demorando = true;
      try { await hacer(); } finally { demorando = false; }
      if (!antes) await panel.unroute(DEMORA);
      lenta = antes;
    },
    /** Hace algo con los pedidos del panel detenidos en el camino, tarde lo que
     *  tarde; después salen todos, en orden. */
    async conLoPedidoEnCamino(hacer) {
      let soltar;
      const ya = new Promise((r) => (soltar = r));
      const salen = [];
      const detener = (r) => void salen.push(ya.then(() => r.continue()));
      await panel.route(DEMORA, detener);
      demorando = true;
      try { await hacer(); } finally { demorando = false; soltar(); }
      await Promise.all(salen);
      await panel.unroute(DEMORA, detener);
    },
    /** Espera a que algo sea cierto. Devuelve si pasó. */
    async hasta(cierto, ms = 3000) {
      const van = contar();
      for (;;) {
        if (await cierto()) return true;
        if (van() > ms) return false;
        await new Promise((r) => setTimeout(r, 15));
      }
    },
    /** El programa atendió el Enter: dejó algo listo y vació el campo. */
    atendido: () => panel.waitForFunction(() => document.querySelector('[data-buscador]').value === '' && !/Nada listo/.test(document.body.innerText)),
    /** Enter deja listo lo encontrado, y otro lo manda. El segundo cuenta recién
     *  medio segundo después de que el programa atendió el primero: se espera
     *  desde que el campo quedó vacío, no desde la tecla. */
    async mandarHallado() {
      await panel.locator('[role=option][aria-selected=true]').waitFor();
      await panel.keyboard.press('Enter');
      await casa.atendido();
      await new Promise((r) => setTimeout(r, 600));
      await panel.keyboard.press('Enter');
    },
    /** Lo que ve la iglesia: el texto del proyector, «negro» o el medio. */
    ve: () => proyeccion.evaluate(() => {
      const v = [...document.querySelectorAll('video')].find((x) => getComputedStyle(x).visibility !== 'hidden');
      if (v) return `video ${v.paused ? 'quieto' : 'corre'}`;
      if (document.querySelector('canvas')) return 'pdf';
      // Los renglones, en el orden en que se leen.
      const r = [...document.querySelectorAll('#raiz span')].map((s) => ({ t: s.textContent, ...s.getBoundingClientRect().toJSON() })).sort((a, b) => a.y - b.y || a.x - b.x);
      const t = (r.length ? r.map((s) => s.t).join(' ') : document.getElementById('raiz').innerText).replace(/\s+/g, ' ').trim();
      return t || (document.querySelector('img') ? 'imagen' : 'negro');
    }),
    /** Espera a que se vea eso. Devuelve si pasó. */
    async llega(que, ms = 3000) {
      const van = contar();
      for (;;) {
        const v = await casa.ve();
        if (typeof que === 'string' ? v === que : que.test(v)) return true;
        if (van() > ms) return false;
        await new Promise((r) => setTimeout(r, 15));
      }
    },
    pantallas: (como) => pedir(`prueba/pantallas/${como}`),
    elegira: (...rutas) => pedir('prueba/elegir', rutas),
    soltar: (...rutas) => pedir('prueba/soltar', rutas),
    cerrarVentana: () => pedir('prueba/cerrar'),
    hechos: () => fetch(`${url}/prueba/hechos`).then((r) => r.json()),
    tardanzas: () => fetch(`${url}/prueba/tardanzas`).then((r) => r.json()),
    /** Lo que ocupa la parte de Rust, en MB. */
    memoria: () => Number(/VmRSS:\s+(\d+)/.exec(fs.readFileSync(`/proc/${servidor.pid}/status`, 'utf8'))[1]) / 1024,
    /** Ese rato y nada más: entre los dos clics de una mano. */
    pausa: (ms) => new Promise((r) => setTimeout(r, ms)),
    /** Por lo menos ese rato, y hasta que lo pedido esté atendido. */
    async espera(ms) {
      await new Promise((r) => setTimeout(r, ms));
      if (!demorando) await quieto();
    },
    async cerrar() {
      await navegador.close();
      servidor.kill();
      fs.rmSync(carpeta, { recursive: true, force: true });
    },
  };
  return casa;
}

/** Junta las fallas y termina con error si hubo alguna. */
function cuenta(nombre) {
  let bien = 0;
  let esperando = 0;
  const mal = [];
  const anotar = (que, si, mas) => { if (si) bien++; else { mal.push(que); console.log('MAL', nombre, '·', que, mas); } };
  return {
    /** Con un valor, tiene que ser cierto ya. Con una función, tiene que llegar
     *  a serlo: para lo que se dibuja después de una orden. Lo que nunca tiene
     *  que pasar se mira con un valor. */
    ok(que, si, mas = '', ms = 4000) {
      if (typeof si !== 'function') return anotar(que, si, mas);
      esperando++;
      return (async () => {
        const van = contar();
        const antes = parada;
        for (;;) {
          let error = '';
          const v = await Promise.resolve().then(si).catch((e) => { error = e.message; });
          if (v || van() > ms) {
            esperando--;
            if (v) return anotar(que, v);
            const dice = typeof mas === 'function' ? await Promise.resolve().then(mas).catch(String) : mas;
            // Falló igual. Si llega tarde o nunca son dos problemas distintos.
            while (van() < 12_000 && !(await Promise.resolve().then(si).catch(() => false))) await new Promise((r) => setTimeout(r, 50));
            const tarde = van() < 12_000 ? `llegó a los ${van()} ms` : 'no llegó nunca';
            return anotar(que, false, `${dice} ${error} · ${tarde}, con la máquina parada ${parada - antes} ms`);
          }
          await new Promise((r) => setTimeout(r, 15));
        }
      })();
    },
    fin() {
      if (esperando) anotar('todo lo que espera lleva await', false, `faltan ${esperando}`);
      console.log(mal.length ? `${nombre}: ${mal.length} fallas de ${bien + mal.length}` : `${nombre}: ${bien} en verde`);
      return mal.length;
    },
  };
}

/** El wifi entre un aparato y la computadora, para poder cortarlo de verdad:
 *  va como `proxy` del contexto. */
async function wifi() {
  const net = require('node:net');
  let anda = true;
  const cables = new Set();
  const s = net.createServer((de) => {
    if (!anda) return de.destroy();
    de.once('data', (d) => {
      const [, puerto] = /^\w+ http:\/\/127\.0\.0\.1:(\d+)\//.exec(d.toString('latin1')) ?? [];
      if (!puerto) return de.destroy();
      const a = net.connect(+puerto, '127.0.0.1');
      // Una conexión por pedido: así no hay que leer más de una cabeza.
      a.write(Buffer.from(d.toString('latin1').replace(/^(\w+) http:\/\/[^/]+/, '$1 ').replace(/\r\nProxy-Connection: [^\r]*/i, '\r\nConnection: close'), 'latin1'));
      de.pipe(a).pipe(de);
      for (const c of [de, a]) { cables.add(c); c.on('error', () => {}); c.on('close', () => { cables.delete(c); de.destroy(); a.destroy(); }); }
    });
    de.on('error', () => {});
  });
  await new Promise((r) => s.listen(0, '127.0.0.1', r));
  return {
    proxy: { server: `http://127.0.0.1:${s.address().port}`, bypass: '<-loopback>' },
    cortar() { anda = false; cables.forEach((c) => c.destroy()); },
    volver() { anda = true; },
    cerrar() { cables.forEach((c) => c.destroy()); s.close(); },
  };
}

module.exports = { abrir, cuenta, wifi };
