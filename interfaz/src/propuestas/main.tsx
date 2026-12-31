// Las tres propuestas del panel, para usarlas en Chrome. No entra en el programa.
import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { A } from "./A";
import { B } from "./B";
import { C } from "./C";
import type { Momento } from "./culto";
import { usarCulto } from "./usarCulto";

const PROPUESTAS = {
  a: { nombre: "A · Mesa", ver: A, idea: "El programa, el texto y el proyector, cada uno en su columna." },
  b: { nombre: "B · Dos pantallas", ver: B, idea: "Lo listo y lo que está en vivo, del mismo tamaño, con un botón en el medio." },
  c: { nombre: "C · Guion", ver: C, idea: "El sábado como una hoja que se despliega. El proyector, abajo." },
} as const;
type Letra = keyof typeof PROPUESTAS;
const LETRAS = Object.keys(PROPUESTAS) as Letra[];
const MOMENTOS: [Momento, string][] = [
  ["vacio", "Vacío"], ["preparado", "Sábado preparado"], ["vivo", "Versículo en vivo, himno listo"], ["video", "Video corriendo"],
];

const leer = () => {
  const [p, m] = location.hash.slice(1).split("/");
  return LETRAS.includes(p as Letra) && MOMENTOS.some(([k]) => k === m) ? { p: p as Letra, m: m as Momento } : null;
};

function Una({ p, m }: { p: Letra; m: Momento }) {
  const c = usarCulto(m);
  const Ver = PROPUESTAS[p].ver;
  return <Ver c={c} />;
}

function Indice() {
  return (
    <div className="h-full overflow-y-auto">
      <main className="mx-auto max-w-[1000px] px-8 py-14">
        <h1 className="text-[40px] leading-tight font-semibold tracking-tight text-blanco">Tres paneles para elegir</h1>
        <p className="mt-3 max-w-[62ch] text-[17px] text-tenue">
          Se usan de verdad: escribí, Enter, flechas, Esc. Con Alt 1, 2 y 3 cambiás de propuesta; con Alt Q, W, E y R, de momento; con Alt 0 volvés acá. Los datos son de ejemplo.
        </p>
        {LETRAS.map((p) => (
          <section key={p} className="mt-10 border-t border-linea pt-6">
            <h2 className="text-xl font-semibold text-blanco">{PROPUESTAS[p].nombre}</h2>
            <p className="mt-1 text-tenue">{PROPUESTAS[p].idea}</p>
            <div className="mt-4 grid grid-cols-4 gap-3">
              {MOMENTOS.map(([m, t]) => (
                <a key={m} href={`#${p}/${m}`} className="flex h-14 items-center rounded-lg border border-linea bg-caja px-4 text-tinta hover:border-linea2 hover:bg-caja2">{t}</a>
              ))}
            </div>
          </section>
        ))}
      </main>
    </div>
  );
}

function Todo() {
  const [donde, ir] = useState(leer);
  useEffect(() => {
    const cambio = () => ir(leer());
    const tecla = (ev: KeyboardEvent) => {
      if (!ev.altKey) return;
      const { p, m } = leer() ?? { p: "a" as Letra, m: "vacio" as Momento };
      const letra = LETRAS[["Digit1", "Digit2", "Digit3"].indexOf(ev.code)];
      const momento = MOMENTOS[["KeyQ", "KeyW", "KeyE", "KeyR"].indexOf(ev.code)]?.[0];
      if (ev.code === "Digit0") location.hash = "";
      else if (letra || momento) location.hash = `${letra ?? p}/${momento ?? m}`;
      else return;
      ev.preventDefault();
    };
    addEventListener("hashchange", cambio);
    addEventListener("keydown", tecla);
    return () => {
      removeEventListener("hashchange", cambio);
      removeEventListener("keydown", tecla);
    };
  }, []);
  return donde ? <Una key={`${donde.p}${donde.m}`} {...donde} /> : <Indice />;
}

createRoot(document.getElementById("raiz")!).render(<StrictMode><Todo /></StrictMode>);
