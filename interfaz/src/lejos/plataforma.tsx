// Lo que mira quien está adelante, de lejos y de reojo: la hora, lo que ve la
// iglesia, lo que sigue, y lo que le quieran decir. No manda nada.
import { cn } from "cn";
import { WifiOff } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { CuadroDibujado, reloj, usarFalta } from "@/cuadro";
import { ahora, alCambiar, conectar, type Cosa, leer, ponerEnHora, usar } from "@/nucleo";
import { deQuien, Monitor, nombre, Titulo } from "@/panel/piezas";
import { usarConexion } from "@/red";
import { elegirIdioma, idioma, t } from "@/textos";
import { enVentana } from "@/transporte";
import { Pin } from "./pin";

/** La hora de la computadora del culto, no la de la tablet. */
function Hora() {
  const [, latir] = useState(0);
  useEffect(() => {
    let r = 0;
    const seguir = () => {
      latir((n) => n + 1);
      r = window.setTimeout(seguir, 1000 - (ahora() % 1000) + 5);
    };
    seguir();
    return () => clearTimeout(r);
  }, []);
  return <time className="text-[11cqw] leading-[0.9] portrait:text-[17cqw] font-semibold text-blanco tabular-nums">{new Intl.DateTimeFormat(idioma, { hour: "numeric", minute: "2-digit" }).format(ahora())}</time>;
}

/** Lo que le queda a quien habla; después, cuánto se pasó. */
function TiempoDeHablar({ fin }: { fin: number }) {
  const [, latir] = useState(0);
  useEffect(() => {
    const r = setInterval(() => latir((n) => n + 1), 250);
    return () => clearInterval(r);
  }, []);
  const queda = (fin - ahora()) / 1000;
  return <Tiempo aviso={queda <= 0}>{queda > 0 ? t("plataforma.queda", reloj(queda)) : t("plataforma.pasado", reloj(-queda))}</Tiempo>;
}

const Tiempo = ({ children, aviso }: { children: ReactNode; aviso?: boolean }) => (
  <span className={cn("text-[5.2cqw] leading-none font-semibold portrait:text-[7.4cqw] tabular-nums", aviso ? "text-aviso" : "text-blanco")}>{children}</span>
);

const Dato = ({ nombre, partes, children }: { nombre: string; partes?: boolean; children: ReactNode }) => (
  <div>
    <p className="text-[1.7cqw] leading-tight text-tenue portrait:text-[3.2cqw]">{nombre}</p>
    <p className={cn("text-[2.9cqw] leading-[1.15] text-blanco portrait:text-[5.6cqw]", !partes && "line-clamp-3")}>{children}</p>
  </div>
);

/** Qué es y a quién le toca: cada uno con sus renglones, así ninguno tapa al otro. */
const Momento = ({ cosa, corto }: { cosa: Cosa; corto?: boolean }) => <><span className="line-clamp-2">{nombre(cosa)}</span>{deQuien(cosa) && <span className={cn("text-[0.72em] text-tinta", corto ? "line-clamp-1" : "line-clamp-2")}>{deQuien(cosa)}</span>}</>;

function Pantalla() {
  const p = usar("plataforma");
  const { video: v } = usar("tiempos");
  const cuenta = usarFalta(v?.fin ?? null, v?.falta ?? null);
  const monitor = usar("monitor");
  const fotograma = usar("fotograma");
  const falta = p.vivo?.cosa.clase === "cuenta" ? cuenta : v && v.total !== null ? v.total - v.segundos : null;
  const cortada = usarConexion() === "cortada";
  const cartel = cortada || !!p.mensaje;
  // El cartel de abajo, o un dato más, le saca lugar a lo que sigue.
  const apretado = cartel || (!!p.despues && !p.negro);
  return (
    <div className="h-full bg-black [container-type:size]">
      <div className="flex h-full cursor-none flex-col gap-[2cqh] p-[2.5cqw]">
        <header className="flex shrink-0 items-end justify-between">
          <Hora />
          <div className="flex flex-col items-end gap-[1cqh]">
            {p.fin !== null && <TiempoDeHablar fin={p.fin} />}
            {v && falta !== null && <Tiempo>{t("tiempo.faltan", reloj(falta))}</Tiempo>}
          </div>
        </header>
        <div className="flex min-h-0 flex-1 items-start gap-[2.5cqw] portrait:flex-col portrait:gap-[3cqh]">
          <Monitor className={cn("w-[min(60cqw,calc((76cqh-11cqw)*16/9))] shrink-0 portrait:w-full", !p.negro && "border-vivo/60")}>
            {p.negro ? <p className="absolute inset-0 flex items-center justify-center text-[2.4cqw] text-tenue portrait:text-[4cqw]">{t("plataforma.negro")}</p> : <CuadroDibujado cuadro={monitor} fotograma={fotograma} />}
          </Monitor>
          <div className={cn("flex flex-1 flex-col", apretado ? "gap-[2cqh]" : "gap-[3cqh]")}>
            {p.momento && <Dato nombre={t("momento.ahora")} partes><Momento cosa={p.momento} /></Dato>}
            {p.vivo && !p.negro && <Dato nombre={t("monitor.en_vivo")}><Titulo cosa={p.vivo.cosa} /></Dato>}
            {p.despues && !p.negro && <Dato nombre={t("plataforma.despues")}>{p.despues}</Dato>}
            <Dato nombre={t("sigue")} partes={p.sigue?.clase === "momento"}>{p.sigue ? p.sigue.clase === "momento" ? <Momento cosa={p.sigue} corto={apretado} /> : <Titulo cosa={p.sigue} /> : <span className="text-tenue">{t("plataforma.no_hay_mas")}</span>}</Dato>
          </div>
        </div>
        {cartel && (
          <p role="alert" className={cn("flex shrink-0 items-center justify-center gap-[2cqw] rounded-[1cqw] px-[2cqw] py-[1.5cqh] text-center text-[4.4cqw] leading-[1.1] font-semibold portrait:text-[7cqw]", cortada ? "border border-aviso text-aviso" : "bg-blanco text-negro")}>
            {cortada && <WifiOff className="size-[4cqw]" strokeWidth={1.75} />}{cortada ? t("celular.sin_conexion") : p.mensaje}
          </p>
        )}
      </div>
    </div>
  );
}

let listo = false;
function Plataforma() {
  if (usarConexion() === "pin") return <Pin />;
  return listo ? <Pantalla /> : null;
}

elegirIdioma(navigator.language.startsWith("en") ? "en" : "es");
const raiz = createRoot(document.getElementById("raiz")!);
document.addEventListener("contextmenu", (ev) => ev.preventDefault());
raiz.render(<Plataforma />);
conectar(["plataforma", "monitor", "tiempos", "fotograma", "hora"], () => {
  const poner = () => elegirIdioma(leer("plataforma").idioma);
  poner();
  alCambiar("plataforma", poner);
  listo = true;
  raiz.render(<Plataforma key="listo" />);
});
alCambiar("hora", () => ponerEnHora(leer("hora")[1]));
// Una tablet que se apaga sola no sirve de nada adelante.
if (!enVentana) {
  const despierta = () => void navigator.wakeLock?.request("screen").catch(() => {});
  document.addEventListener("pointerdown", despierta);
}
