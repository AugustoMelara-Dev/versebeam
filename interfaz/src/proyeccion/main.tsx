// La ventana de proyección. No tiene botones ni datos propios: dibuja el cuadro
// que manda Rust y, si no sabe qué va, queda en negro.
import { cn } from "cn";
import { memo, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { CuentaDibujada, FondoDibujado, laminaDe, PaginaPdf, TextoDibujado } from "@/cuadro";
import { alCambiar, conectar, type Cuadro, type Fondo, leer, type Medio, medir, midiendo, type Proxima, urlDe } from "@/nucleo";
import { dibujarPagina } from "@/pdf";

const NEGRO: Cuadro = { tipo: "negro", detras: null };
/** Lo que tarda en aparecer lo nuevo. Está también en estilo.css. */
const APARECE = 120;

/** Un video: obedece a Rust y le cuenta por dónde va. */
function Video({ m, seVe }: { m: Medio; seVe: boolean }) {
  const v = useRef<HTMLVideoElement>(null);
  const de = useRef(m);
  de.current = m;
  const { envio, corre, saltos, desde, volumen } = m;

  useLayoutEffect(() => {
    v.current!.volume = volumen / 100;
  }, [volumen]);
  // Otro envío del mismo video, o un salto: va a ese punto.
  useLayoutEffect(() => {
    const e = v.current!;
    if (Math.abs(e.currentTime - desde) > 0.05) e.currentTime = desde;
  }, [envio, saltos]);
  useLayoutEffect(() => {
    const e = v.current!;
    if (!corre) return e.pause();
    e.play().catch((x: DOMException) => {
      // Cortado por una pausa: no es una falla.
      if (x.name !== "AbortError") medir({ tipo: "fallo", envio });
    });
  }, [envio, corre]);
  useEffect(() => {
    const e = v.current!;
    // Una foto chica por segundo, para que el operador vea lo mismo que la iglesia.
    const lienzo = document.createElement("canvas");
    const reloj = setInterval(() => {
      const { envio: n } = de.current;
      if (!n || !e.videoWidth || e.readyState < 2 || (e.paused && e.dataset.foto === `${n}:${e.currentTime}`)) return;
      lienzo.width = 480;
      lienzo.height = Math.round((480 * e.videoHeight) / e.videoWidth);
      lienzo.getContext("2d")!.drawImage(e, 0, 0, lienzo.width, lienzo.height);
      e.dataset.foto = `${n}:${e.currentTime}`;
      medir({ tipo: "fotograma", envio: n, datos: lienzo.toDataURL("image/jpeg", 0.7) });
    }, 1000);
    return () => {
      clearInterval(reloj);
      e.removeAttribute("src");
      e.load();
    };
  }, []);

  const avance = () => {
    const e = v.current!;
    const n = de.current.envio;
    if (n && Number.isFinite(e.duration)) medir({ tipo: "avance", envio: n, segundos: e.currentTime, total: e.duration });
  };
  return (
    <video
      ref={v} src={urlDe(m.id)} crossOrigin="anonymous" preload="auto" playsInline
      className={cn("absolute inset-0 size-full bg-black object-contain", !seVe && "invisible")}
      onTimeUpdate={avance} onLoadedMetadata={avance} onSeeked={avance}
      onEnded={() => medir({ tipo: "termino", envio: de.current.envio })}
      onError={() => de.current.envio && medir({ tipo: "fallo", envio: de.current.envio })}
    />
  );
}

/** Los videos cargados: el que está puesto y el que viene. El que viene ya
 *  está abierto cuando se lo manda, y empieza en el acto. */
function Videos({ puesto, proximo, seVe }: { puesto: Medio | null; proximo: Medio | null; seVe: boolean }) {
  const hay = [puesto, proximo].filter((m, i, v): m is Medio => m?.clase === "video" && v.findIndex((x) => x?.id === m.id) === i);
  return hay.map((m) => <Video key={m.id} m={m} seVe={seVe && m === puesto} />);
}

const FondoFijo = memo(FondoDibujado, (a, b) => JSON.stringify(a) === JSON.stringify(b));

/** El fondo nuevo aparece encima del viejo; si es el mismo, no se toca. */
function Fondos({ fondo }: { fondo: Fondo | null }) {
  const [pila, poner] = useState<{ clave: string; fondo: Fondo }[]>([]);
  const clave = fondo ? JSON.stringify(fondo) : "";
  const ultimo = pila[pila.length - 1]?.clave ?? "";
  if (clave !== ultimo) poner(fondo ? [...pila.slice(-1), { clave, fondo }] : []);
  useEffect(() => {
    const r = setTimeout(() => poner((p) => (p.length > 1 ? p.slice(-1) : p)), APARECE + 80);
    return () => clearTimeout(r);
  }, [clave]);
  return pila.map((f, i) => (
    <div key={f.clave} className={cn("absolute inset-0", i > 0 && "aparece")}><FondoFijo fondo={f.fondo} /></div>
  ));
}

const guardadas = new Map<string, HTMLImageElement>();
/** Deja la imagen leída y abierta: sale entera, no de a partes. */
function traer(url: string) {
  let i = guardadas.get(url);
  if (!i) {
    i = new Image();
    i.src = url;
    guardadas.set(url, i);
    if (guardadas.size > 12) guardadas.delete(guardadas.keys().next().value!);
  }
  return i.decode().catch(() => {});
}
const imagenesDe = (p: { lamina: string | null; imagen: string | null }) =>
  [p.lamina && laminaDe(p.lamina), p.imagen && urlDe(p.imagen)].filter((u): u is string => !!u);

function preparar(p: Proxima | null) {
  if (!p) return;
  imagenesDe(p).forEach(traer);
  if (p.medio?.clase === "imagen") void traer(urlDe(p.medio.id));
  if (p.medio?.clase === "pdf") void dibujarPagina(p.medio.id, p.medio.pagina, 320, 180).catch(() => {});
}

/** Lo que se espera a que una imagen termine de abrirse antes de mostrar igual. */
const ESPERA = 400;

function Proyeccion() {
  const [[n, cuadro], poner] = useState<[number, Cuadro]>([0, NEGRO]);
  const [proximo, ponerProximo] = useState<Medio | null>(null);

  useEffect(() => {
    let ultimo = -1;
    const llega = () => {
      const [n, c] = leer("cuadro");
      // Un cuadro atrasado no pisa a uno nuevo.
      if (n < ultimo) return;
      ultimo = n;
      const faltan = c.tipo === "texto" || c.tipo === "cuenta" ? imagenesDe(c.fondo) : c.tipo === "medio" && c.clase === "imagen" ? [urlDe(c.id)] : [];
      const sinAbrir = faltan.filter((u) => !guardadas.get(u)?.complete);
      if (!sinAbrir.length) return poner([n, c]);
      const mostrar = () => n === ultimo && poner([n, c]);
      void Promise.race([Promise.all(sinAbrir.map(traer)), new Promise((r) => setTimeout(r, ESPERA))]).then(mostrar);
    };
    const viene = () => {
      const p = leer("proxima");
      preparar(p);
      ponerProximo(p?.medio?.clase === "video" ? { ...p.medio, envio: 0 } : null);
    };
    alCambiar("cuadro", llega);
    alCambiar("proxima", viene);
    conectar(["cuadro", "proxima"], () => {});
    if (midiendo) void import("./ritmo");

    const tecla = (ev: KeyboardEvent) => {
      ev.preventDefault();
      if (!ev.repeat && !ev.ctrlKey && !ev.altKey && !ev.metaKey) medir({ tipo: "tecla", tecla: ev.key });
    };
    const nada = (ev: Event) => ev.preventDefault();
    addEventListener("keydown", tecla);
    addEventListener("contextmenu", nada);
    return () => {
      removeEventListener("keydown", tecla);
      removeEventListener("contextmenu", nada);
    };
  }, []);

  // Dos cuadros de pantalla después ya se vio.
  useEffect(() => {
    if (n) requestAnimationFrame(() => requestAnimationFrame(() => medir({ tipo: "pintado", cuadro: n })));
  }, [n]);

  const medio = cuadro.tipo === "medio" ? cuadro : cuadro.tipo === "negro" ? cuadro.detras : null;
  const seVe = cuadro.tipo === "medio";
  const fallo = () => medio && medir({ tipo: "fallo", envio: medio.envio });
  return (
    <div className="fixed inset-0 cursor-none overflow-hidden bg-black">
      <Fondos fondo={cuadro.tipo === "texto" || cuadro.tipo === "cuenta" ? cuadro.fondo : null} />
      {cuadro.tipo === "texto" && <div key={n} className="aparece absolute inset-0"><TextoDibujado cuadro={cuadro} /></div>}
      {cuadro.tipo === "cuenta" && <div className="aparece absolute inset-0"><CuentaDibujada cuadro={cuadro} /></div>}
      <Videos puesto={medio} proximo={proximo} seVe={seVe} />
      {seVe && medio?.clase === "imagen" && (
        <img key={n} src={urlDe(medio.id)} alt="" onError={fallo} className="aparece absolute inset-0 size-full bg-black object-contain" />
      )}
      {seVe && medio?.clase === "pdf" && <div className="aparece absolute inset-0"><PaginaPdf id={medio.id} pagina={medio.pagina} grande alFallar={fallo} /></div>}
    </div>
  );
}

createRoot(document.getElementById("raiz")!).render(<Proyeccion />);
