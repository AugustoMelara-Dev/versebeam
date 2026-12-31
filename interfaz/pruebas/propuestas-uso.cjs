// Usa cada propuesta con el teclado y comprueba la promesa sobre lo que se ve.
// Necesita Playwright y haber corrido `pnpm propuestas`.
const { chromium } = require('playwright');
const PAGINA = require('node:url').pathToFileURL(require('node:path').join(__dirname, '../dist-propuestas/propuestas.html')).href + '#';
(async()=>{const b=await chromium.launch();let mal=0;const ok=(l,n,c)=>{if(!c){mal++;console.log('MAL',l,n)}};
await Promise.all('abc'.split('').map(async l=>{const p=await b.newPage({viewport:{width:1366,height:768}});const ir=async m=>{await p.goto('about:blank');await p.goto(PAGINA+l+'/'+m);await p.waitForTimeout(200)};
const vivo=()=>p.evaluate(()=>{const m=[...document.querySelectorAll('.aspect-video')];const s=[...document.querySelectorAll('span')].findLast(e=>/^(En vivo|En negro)$/.test(e.textContent)&&e.querySelector('i'));const n=s.nextElementSibling?.textContent;return s.textContent+'|'+n});
const k=x=>p.keyboard.press(x),t=x=>p.keyboard.type(x);
await ir('vacio');ok(l,'vacio negro',(await vivo()).startsWith('En negro'));
await t('jn316');ok(l,'escribir no manda',(await vivo()).startsWith('En negro'));
await k('Enter');ok(l,'enter manda '+await vivo(),(await vivo())==='En vivo|Juan 3:16');
await k('ArrowDown');ok(l,'abajo '+await vivo(),/Juan 3:17/.test(await vivo()));await k('ArrowDown');ok(l,'abajo2 '+await vivo(),/Juan 3:18/.test(await vivo()));
await t('corazon');await k('ArrowDown');ok(l,'elegir no cambia',/Juan 3:18/.test(await vivo()));await k('Enter');ok(l,'enter prepara',/Juan 3:18/.test(await vivo()));await p.waitForTimeout(600);await k('Enter');ok(l,'segundo enter manda '+await vivo(),!/Juan 3:18/.test(await vivo()));
await k('Escape');ok(l,'esc negro',(await vivo()).startsWith('En negro'));await k('Shift+F8');ok(l,'shift f8 vuelve',(await vivo()).startsWith('En vivo'));
await k('F8');await k('F8');ok(l,'f8 siempre negro',(await vivo()).startsWith('En negro'));
await t('h331');const h=await vivo();ok(l,'h331 no manda',h.startsWith('En negro'));await k('Enter');ok(l,'h331 '+await vivo(),/Firmes/.test(await vivo()));
await t('zzzz');await k('Enter');ok(l,'nada',/Firmes/.test(await vivo()));await k('Escape');ok(l,'esc borra, no negro',(await vivo()).startsWith('En vivo'));
await ir('video');const a=await p.locator('text=/faltan \\d/').textContent();await p.waitForTimeout(1300);const c=await p.locator('text=/faltan \\d/').textContent();ok(l,'corre '+a+c,a!==c);await k('Control+Space');const d=await p.locator('text=/faltan \\d/').textContent();await p.waitForTimeout(1200);ok(l,'pausa',d===await p.locator('text=/faltan \\d/').textContent());
await k('Control+ArrowDown');ok(l,'ctrl abajo solo prepara',/Informativo/.test(await vivo()));
// los controles no se mueven
const pos=async()=>JSON.stringify(await p.evaluate(()=>[...document.querySelectorAll('button')].filter(b=>/^(Anterior|Siguiente|Negro|Volver|Mandar)/.test(b.ariaLabel||b.textContent.trim())).map(b=>{const r=b.getBoundingClientRect();return [r.x|0,r.y|0]})));
const ps=[];for(const m of ['vacio','preparado','vivo','video']){await ir(m);ps.push(await pos())}ok(l,'controles fijos '+[...new Set(ps)],new Set(ps).size===1);
const chico=await p.evaluate(()=>[...document.querySelectorAll('body *')].filter(e=>[...e.childNodes].some(n=>n.nodeType==3&&n.textContent.trim())&&!e.closest('.aspect-video')&&parseFloat(getComputedStyle(e).fontSize)<11).length);ok(l,'letra chica '+chico,chico===0);
}));console.log(mal?mal+' fallas':'uso en verde');await b.close();process.exitCode=mal?1:0})()
