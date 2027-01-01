// El teclado del culto: lo que se escribe va siempre al buscador. Qué hace cada
// tecla está en la ventana de F1 (`teclas.tsx`).
import { escritura, haz, leer, type Orden } from "@/nucleo";
import { abrir, tapado } from "./dialogos";
import { alBuscador } from "./piezas";

const ordenDe = (ev: KeyboardEvent): Orden | null => {
  const [leidas, busca] = leer("busca");
  const campo = document.querySelector<HTMLInputElement>("[data-buscador]");
  const foco = document.activeElement;
  // Lo recién escrito todavía puede estar viajando: ahí las flechas eligen,
  // nunca avanzan lo que está en vivo.
  const escrito = !!campo?.value;
  const eligiendo = escrito && (leidas !== escritura() || (!busca.exacta && busca.hallados.length > 0));
  const ctrl = ev.ctrlKey || ev.metaKey;
  const paso = { ArrowDown: 1, ArrowUp: -1, PageDown: 1, PageUp: -1 }[ev.key];
  if (paso) {
    if (foco?.matches("[role=slider]")) return null;
    if (ev.shiftKey) return { tipo: "empezar", paso };
    if (ctrl) return { tipo: "delPrograma", paso };
    // Una tecla apretada recorre lo encontrado, pero no pasa de a diez versículos.
    if (eligiendo) return { tipo: "marcar", paso };
    return ev.repeat ? null : { tipo: "paso", paso };
  }
  if (ctrl && ev.key === "Enter") return ev.repeat ? null : { tipo: "ya", cual: null };
  if (ctrl) {
    switch (ev.key.toLowerCase()) {
      case " ": return { tipo: "pausa" };
      // Con algo escrito, Ctrl Z corrige lo escrito. Apretada de más no sigue
      // con el programa, ni trae algo que ya se había borrado del buscador.
      case "z": case "y":
        if (escrito) return null;
        ev.preventDefault();
        return ev.repeat ? null : { tipo: ev.shiftKey || ev.key.toLowerCase() === "y" ? "rehacer" : "deshacer" };
      // Lo sumado queda elegido: lo próximo que se escriba lo reemplaza.
      // Apretada de más no agrega: desde la fila de un momento, la primera elige dónde.
      case "l": if (ev.repeat) return null; campo?.select(); return { tipo: "agregar", seccion: null };
      case "h": return { tipo: "loDeAntes" };
      case "t": return { tipo: "otroFondo" };
      case "m": return { tipo: "marcarFrase" };
      case "d": return { tipo: "doble" };
      case "b": return { tipo: "intercambiar" };
      case "+": case "=": return { tipo: "letra", paso: 1 };
      case "-": return { tipo: "letra", paso: -1 };
      default: return null;
    }
  }
  if (ev.repeat) return null;
  switch (ev.key) {
    case "Enter": {
      if (foco !== campo && foco?.matches("button,[role=slider]")) return null;
      const fila = foco?.closest<HTMLElement>("[data-fila]")?.dataset.fila;
      if (!fila) return { tipo: "enter" };
      alBuscador();
      return { tipo: "enterEnFila", id: Number(fila) };
    }
    case "Escape": return { tipo: "escape" };
    case "F3": return { tipo: "ver", que: "libros" };
    case "F4": return { tipo: "ver", que: "himnos" };
    case "F5": return { tipo: "presentar" };
    case "F6": return { tipo: "prepararPortada" };
    case "F7": return { tipo: "verCanciones" };
    default: return null;
  }
};

/** Lo que el navegador haría por su cuenta: recargar, buscar, imprimir, zoom. */
const delNavegador = (ev: KeyboardEvent) =>
  /^F\d+$/.test(ev.key) || ((ev.ctrlKey || ev.metaKey) && !/^[acvxyz]$/i.test(ev.key) && ev.key !== "Control" && !ev.key.startsWith("Arrow"));

/** Cuándo fue el último Enter de un cuadro: pudo cerrarlo desde cualquiera de
 *  sus botones, y el de más no manda. Rust cuida igual lo que se guarda. */
let delCuadro = -Infinity;
const MS_ENTER_REPETIDO = 500;

function tecla(ev: KeyboardEvent) {
  if (ev.key !== "Enter") {
    if (ev.key !== "Control" && ev.key !== "Meta") delCuadro = -Infinity;
  } else if (ev.defaultPrevented || tapado()) {
    delCuadro = ev.timeStamp;
  } else if (ev.timeStamp < delCuadro + MS_ENTER_REPETIDO) {
    return ev.preventDefault();
  }
  // Un cuadro abierto ya usó la tecla (Esc lo cierra y nada más).
  if (ev.defaultPrevented) return;
  if (ev.key === "F8") {
    ev.preventDefault();
    if (!ev.repeat) haz({ tipo: ev.shiftKey ? "volver" : "apagar" });
    return;
  }
  if (!tapado() && !document.querySelector("[role=menu]") && !ev.altKey) {
    if (ev.key === "F1") abrir({ que: "teclas" });
    const orden = ordenDe(ev);
    if (orden) {
      ev.preventDefault();
      return haz(orden);
    }
    const foco = document.activeElement;
    const escribe = foco?.matches("input,textarea");
    if (!escribe && ev.key.length === 1 && ev.key !== " " && !ev.ctrlKey && !ev.metaKey) alBuscador();
  }
  if (delNavegador(ev)) ev.preventDefault();
}

/** Un clic no se lleva el foco: Enter sigue siendo «Mandar». */
function clic(ev: MouseEvent) {
  delCuadro = -Infinity;
  const e = ev.target as HTMLElement;
  if (!e.closest("input,textarea,[role=slider],[role=dialog],[role=menu]")) ev.preventDefault();
}

export function escucharTeclado() {
  document.addEventListener("keydown", tecla);
  document.addEventListener("mousedown", clic);
  document.addEventListener("contextmenu", (ev) => (ev.target as HTMLElement).closest("input,textarea") || ev.preventDefault());
  // Ctrl y la rueda agrandan la página en WebView2.
  document.addEventListener("wheel", (ev) => ev.ctrlKey && ev.preventDefault(), { passive: false });
  // Al volver de otra ventana, se sigue escribiendo donde estaba.
  addEventListener("focus", () => tapado() || document.activeElement?.matches("input,textarea") || alBuscador());
}
