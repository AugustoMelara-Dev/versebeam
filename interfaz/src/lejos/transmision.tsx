// Lo que OBS pone sobre la cámara: el texto que la iglesia está viendo, en una
// franja abajo. Con `?entera`, en toda la pantalla. Sin nada en vivo, o si no
// se sabe qué hay, no dibuja nada.
import { cn } from "cn";
import { useLayoutEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { conectar, usar } from "@/nucleo";
import { usarConexion } from "@/red";

const ENTERA = new URLSearchParams(location.search).has("entera");
/** La letra más grande y la más chica, y hasta dónde llega el texto, en partes
 *  del alto. */
const [GRANDE, CHICA, ALTO] = ENTERA ? [0.085, 0.03, 0.88] : [0.05, 0.024, 0.36];

function Texto({ renglones, pie }: { renglones: string[]; pie: string }) {
  const caja = useRef<HTMLDivElement>(null);
  const [, otraVez] = useState(0);
  // Se achica hasta que entra.
  useLayoutEffect(() => {
    const c = caja.current!;
    let tam = GRANDE;
    const poner = () => { c.style.fontSize = `${tam * innerHeight}px`; };
    for (poner(); tam > CHICA && c.offsetHeight > ALTO * innerHeight; poner()) tam *= 0.95;
  });
  useLayoutEffect(() => {
    const medir = () => otraVez((n) => n + 1);
    void document.fonts.ready.then(medir);
    window.addEventListener("resize", medir);
    return () => window.removeEventListener("resize", medir);
  }, []);
  return (
    <div className={cn("aparece fixed flex justify-center", ENTERA ? "inset-0 items-center bg-negro/85" : "inset-x-[4vw] bottom-[5vh]")}>
      <div ref={caja} data-texto className={cn("px-[1.1em] py-[0.55em] text-center text-blanco [text-shadow:0_0.04em_0.12em_#000]", ENTERA ? "max-w-[88vw]" : "w-full rounded-[0.3em] bg-negro/80")}>
        {renglones.map((r, i) => <p key={i} className="font-serif leading-[1.25] font-semibold text-balance">{r}</p>)}
        {pie && <p className="mt-[0.35em] text-[0.62em] leading-tight font-semibold">{pie}</p>}
      </div>
    </div>
  );
}

function Transmision() {
  const v = usar("transmision");
  const conexion = usarConexion();
  return v && conexion === "bien" ? <Texto key={JSON.stringify(v)} {...v} /> : null;
}

const raiz = createRoot(document.getElementById("raiz")!);
conectar(["transmision"], () => raiz.render(<Transmision />));
