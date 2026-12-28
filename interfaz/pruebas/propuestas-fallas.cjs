// Las fallas que encontró el revisor, como pruebas sobre lo que se ve.
// Necesita Playwright y haber corrido `pnpm propuestas`.
const { chromium } = require('playwright');
const PAGINA = require('node:url').pathToFileURL(require('node:path').join(__dirname, '../dist-propuestas/propuestas.html')).href + '#';
(async()=>{const b=await chromium.launch();let mal=0;const ok=(l,n,c,x='')=>{if(!c){mal++;console.log('MAL',l,n,x)}};
await Promise.all('abc'.split('').map(async l=>{const p=await b.newPage({viewport:{width:1366,height:768}});
const ir=async m=>{await p.goto('about:blank');await p.goto(PAGINA+l+'/'+m);await p.waitForTimeout(200)};
const senal=re=>p.evaluate(r=>{const s=[...document.querySelectorAll('span')].findLast(e=>new RegExp(r).test(e.textContent)&&e.querySelector('i')&&!e.closest('[draggable]'));return s?s.textContent+'|'+(s.nextElementSibling?.textContent??s.parentElement.nextElementSibling?.textContent??''):''},re);
const vivo=()=>senal('^(En vivo|En negro)$');const listo=()=>p.evaluate(()=>document.body.innerText.includes('Nada listo')?'':'listo');
const k=x=>p.keyboard.press(x),t=x=>p.keyboard.type(x);const fila=n=>p.locator('[draggable=true]',{hasText:n}).first();
const monitores=()=>p.evaluate(()=>[...document.querySelectorAll('.aspect-video')].map(m=>getComputedStyle(m.querySelector('.absolute')??m).backgroundColor));
const programa=()=>p.evaluate(()=>[...document.querySelectorAll('[draggable=true]')].map(f=>f.innerText.split('\n')[0]).join());
// 1 Esc no saca del negro
await ir('vivo');await k('Escape');await k('Escape');ok(l,'1 esc esc',(await vivo()).startsWith('En negro'),await vivo());await k('Shift+F8');ok(l,'1 shift f8 vuelve',(await vivo()).startsWith('En vivo'));
// 2 Esc en el cuadro
await ir('vivo');const sem=p.getByRole('button',{name:/Material de la semana/});await sem.click();await p.waitForTimeout(200);await k('Escape');await p.waitForTimeout(250);ok(l,'2 esc cierra el cuadro',(await vivo()).startsWith('En vivo')&&!await p.locator('[data-slot=popover-content]').count());await k('Enter');ok(l,'2 foco vuelve',/Firmes/.test(await vivo()),await vivo());
// 3 Enter después del volumen
await ir('video');await fila('Bienvenida').click();await p.mouse.move(5,5);const v=await p.locator('[role=slider][aria-label=Volumen], [aria-label=Volumen] [role=slider]').first().boundingBox();await p.mouse.click(v.x-10,v.y+v.height/2);await k('Enter');ok(l,'3 enter tras volumen',/Iglesia|Bienvenida/.test(await vivo()),await vivo());
// 4 fondo solo con Mandar
await ir('vivo');const cl=async()=>(await monitores()).filter(x=>x==='rgb(255, 255, 255)').length;await p.getByRole('button',{name:'Claro'}).click();ok(l,'4 fondo solo lo listo',await cl()===1,await cl());ok(l,'4 dice Fondo',await p.getByText('Fondo',{exact:true}).count()===1);await k('Enter');ok(l,'4 sale al mandar',await cl()===1);
// 5 deshacer por pasos
await ir('vivo');const p0=await programa();{await fila('Firmes').scrollIntoViewIfNeeded();const q=l=='c'?'Firmes':'Castillo fuerte';await fila(q).dragTo(fila('Bienvenida'),{sourcePosition:{x:100,y:12},targetPosition:{x:100,y:12}})};const p1=await programa();ok(l,'5 movio',p0!==p1);await k('Control+z');ok(l,'5 deshace mover',await programa()===p0);
for(const n of ['Juan 14','Firmes']){await fila(n).hover();await fila(n).getByRole('button',{name:/Quitar/}).click()}await p.mouse.move(5,5);await k('Control+z');await k('Control+z');ok(l,'5 deshace dos',await programa()===p0);
await fila('Castillo').hover();await fila('Castillo').getByRole('button',{name:/Quitar/}).click();await fila('Bienvenida').click();await k('Control+l');ok(l,'5 aviso ajeno',!await p.getByRole('button',{name:'Deshacer'}).count());
// 6 lo que sigue después de algo buscado
await ir('vivo');await t('jn316');await k('Enter');await k('Control+ArrowDown');await k('Enter');ok(l,'6 sigue',/Firmes/.test(await vivo()),await vivo());
// 7 Enter doble
await ir('video');await t('no se turbe');await k('Enter');await k('Enter');ok(l,'7 enter doble',/Informativo/.test(await vivo()),await vivo());await p.waitForTimeout(600);await k('Enter');ok(l,'7 despues si',/Juan 14:1/.test(await vivo()),await vivo());
// 8 la fila tocada no se corre
for(const [m,n] of [['vivo','Probad'],['preparado','Repaso']]){await ir(m);const y=async()=>(await fila(n).boundingBox()).y;const a=await y();{const r=await fila(n).boundingBox();await p.mouse.click(r.x+120,r.y+10)};await p.waitForTimeout(100);ok(l,'8 fila quieta '+m,Math.abs(a-await y())<1,a+' '+await y())}
// 9 teclado
await ir('vivo');await fila('Probad').focus();await k('Alt+ArrowUp');ok(l,'9 mover',(await programa()).search('Probad')<(await programa()).search('Firmes'));await k('Delete');ok(l,'9 quitar',!/Probad/.test(await programa()));await fila('Bienvenida').focus();await k('Enter');await p.waitForTimeout(600);await k('Enter');ok(l,'9 enter en fila',/Iglesia|Bienvenida/.test(await vivo()),await vivo());
await ir('vivo');await k('Shift+ArrowDown');await k('Shift+ArrowDown');await k('Enter');ok(l,'9 estrofa',(await p.locator('.aspect-video').allTextContents()).some(x=>/Al sagrado nombre/.test(x)));
// 10 en negro la fila lo dice; el mouse no tapa la palabra
await ir('vivo');await k('F8');ok(l,'10 fila en negro',!/En vivo/.test(await fila('Juan 14').innerText())&&/En negro/.test(await fila('Juan 14').innerText()));await ir('vivo');await fila('Juan 14').hover();ok(l,'10 hover',/En vivo/.test(await fila('Juan 14').innerText()));
// 11 video
const falta=()=>p.locator('text=/faltan \\d/').textContent();await ir('video');await k('Space');const f=await falta();await p.waitForTimeout(1300);ok(l,'11 espacio no corta',f!==await falta());await k('Control+Space');await k('F8');await k('Shift+F8');const g=await falta();await p.waitForTimeout(1300);ok(l,'11 pausa se respeta',g===await falta());
// 12 nada cortado en los avisos
await ir('vivo');await fila('Juan 14').hover();await fila('Juan 14').getByRole('button',{name:/Quitar/}).click();ok(l,'12 aviso entero',await p.locator('[role=status] span').first().evaluate(e=>e.scrollWidth<=e.clientWidth));
await fila('Música').click();await p.waitForTimeout(600);await k('Enter');const mu=p.getByText('Música de llamado',{exact:false}).filter({hasText:/\d:\d\d/}).filter({has:p.getByRole('button')}).last();ok(l,'12 musica en un renglon',(await mu.boundingBox())?.height<40);
// menor: a medias
await ir('vacio');await t('jn');ok(l,'13 a medias',!await p.getByText('No hay nada').count());
}));console.log(mal?mal+' fallas':'fallas en verde');await b.close();process.exitCode=mal?1:0})().catch(e=>{console.log(String(e).slice(0,600));process.exit(1)})
