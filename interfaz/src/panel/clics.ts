// Un clic elige y dos mandan. El primero puede abrir otra página o correr la
// lista, y el segundo cae en lo que quedó debajo del mouse: por eso se decide
// acá, en un solo lugar y por dónde cayó el primero.
import { haz } from "@/nucleo";

/** Lo que se elige con un clic y se manda con dos. */
export const ELIGE = { "data-elige": "" };

/** Lo que con dos clics seguidos vale por uno: si no, sale dos veces. */
export const UNA_VEZ = { "data-una-vez": "" };

/** Lo que se acaba de dejar listo sale. */
export const mandar = () => haz({ tipo: "mandar" });

/** Un dedo no cae dos veces en el mismo punto, y no siempre se cuentan sus toques. */
const MS_TOQUE = 500;
const CERCA = 32;
/** Lo más lento que Windows deja poner el doble clic, y un rato para soltar. */
const MS_DOBLE = 1500;

const cosaDe = (x: EventTarget | null) => (x as Element | null)?.closest?.("button,input,textarea,label,[role],[data-elige]") ?? null;

let primero: { cosa: Element | null; t: number; x: number; y: number } | null = null;
let mandado = false;
/** Dónde se apoyó el dedo. */
let apoyo: Element | null = null;

function clic(ev: MouseEvent) {
  // Sin `detail` es del teclado o de un programa: no es una mano.
  if (!ev.detail) return;
  const dedo = (ev as PointerEvent).pointerType === "touch";
  const seguido = !!primero && (ev.detail > 1 || (dedo && ev.timeStamp - primero.t < MS_TOQUE && Math.hypot(ev.clientX - primero.x, ev.clientY - primero.y) < CERCA));
  const cosa = cosaDe(ev.target);
  if (!seguido) {
    // El toque muestra «Proyectar» recién ahí, debajo del dedo: eso es elegir.
    const tapado = dedo && apoyo?.matches("[data-elige]") && cosa !== apoyo ? apoyo : null;
    primero = { cosa: tapado ?? cosa, t: ev.timeStamp, x: ev.clientX, y: ev.clientY };
    mandado = false;
    if (!tapado) return;
    (tapado as HTMLElement).click();
  } else if (primero!.cosa?.matches("[data-elige]")) {
    if (!mandado) mandar();
    mandado = true;
  } else if (cosa === primero!.cosa && !cosa?.matches("[data-una-vez]")) return; // Siguiente, siguiente, siguiente.
  ev.stopPropagation();
  ev.preventDefault();
}

/** Si la página cambia entre apretar y soltar el segundo, lo apretado ya no está
 *  y ese clic no se avisa. Soltar sí: se manda acá, y el clic, si llega, no repite. */
function soltar(ev: MouseEvent) {
  if (ev.button || ev.detail < 2 || mandado || !primero?.cosa?.matches("[data-elige]")) return;
  // El primero tiene que ser el de recién, y en ese lugar.
  if (ev.timeStamp - primero.t > MS_DOBLE || Math.hypot(ev.clientX - primero.x, ev.clientY - primero.y) > CERCA) return;
  mandado = true;
  mandar();
}

export function escucharClics() {
  document.addEventListener("pointerdown", (ev) => { apoyo = cosaDe(ev.target); }, true);
  document.addEventListener("mouseup", soltar, true);
  document.addEventListener("click", clic, true);
}
