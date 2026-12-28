// El panel mínimo del esqueleto: buscar, ver el capítulo y mandar con el
// núcleo de verdad. Lo reemplaza el diseño que elija el dueño.
import { EyeOff } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { cn } from "cn";
import "@/estilo.css";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { CuadroDibujado } from "@/cuadro";
import { type Accion, hacer, pedirVista, type Vista } from "@/nucleo";

const TECLAS: Record<string, Accion> = {
  Enter: { tipo: "enter" }, Escape: { tipo: "escape" }, F5: { tipo: "presentar" },
  ArrowDown: { tipo: "siguiente" }, ArrowUp: { tipo: "anterior" },
};

function Panel() {
  const [v, poner] = useState<Vista | null>(null);
  const [consulta, escribir] = useState("");
  const campo = useRef<HTMLInputElement>(null);
  // Cada pedido espera al anterior: las teclas llegan a Rust en orden. El
  // buscador toma lo que dice Rust solo si no se escribió nada más después.
  const cola = useRef<Promise<unknown>>(Promise.resolve());
  const ultimo = useRef(0);
  const pedir = (f: () => Promise<Vista>) => {
    const turno = ++ultimo.current;
    cola.current = cola.current.then(f).then((n) => {
      poner(n);
      if (turno === ultimo.current) escribir(n.consulta);
    });
  };
  const haz = (a: Accion) => pedir(() => hacer(a));

  useEffect(() => {
    pedir(pedirVista);
    const tecla = (ev: KeyboardEvent) => {
      const a = ev.key === "Tab" ? ({ tipo: "marcar", paso: ev.shiftKey ? -1 : 1 } as const) : TECLAS[ev.key];
      if (!a) return void campo.current?.focus();
      ev.preventDefault();
      if (!ev.repeat || a.tipo === "marcar") haz(a);
    };
    addEventListener("keydown", tecla);
    return () => removeEventListener("keydown", tecla);
  }, []);

  // El versículo elegido o en vivo siempre se ve en la página.
  const aLaVista = v?.elegidos?.[0] ?? v?.versiculoVivo;
  useEffect(() => {
    document.getElementById(`v${aLaVista}`)?.scrollIntoView({ block: "center" });
  }, [v?.capitulo, aLaVista]);

  if (!v) return null;
  const enVivo = v.vivo.tipo !== "negro";
  return (
    <div className="grid h-full grid-cols-[minmax(0,1fr)_420px] grid-rows-[minmax(0,1fr)] overflow-hidden">
      <main className="flex min-h-0 flex-col">
        <input
          ref={campo} autoFocus value={consulta} aria-label="Buscar en la Biblia" placeholder="jn316, sal 23, no se turbe" spellCheck={false}
          onChange={(ev) => { escribir(ev.target.value); haz({ tipo: "escribir", texto: ev.target.value }); }}
          className="m-5 mb-3 h-[42px] rounded-xl border border-linea2 bg-negro px-3.5 font-mono text-blanco outline-none placeholder:text-gris focus:border-celeste"
        />
        {v.hallados.length ? (
          <div className="flex-1 overflow-y-auto px-5">
            {v.hallados.map((h, i) => (
              <div key={h.cita} onClick={() => haz({ tipo: "elegirOpcion", cual: i })}
                className={cn("flex h-11 items-center gap-3 rounded-lg border border-transparent px-3 hover:bg-caja2", i === v.marcado && "border-celeste/60 bg-caja2")}>
                <b className="shrink-0 font-semibold text-blanco">{h.cita}</b><span className="truncate font-serif text-tenue">{h.texto}</span>
              </div>
            ))}
          </div>
        ) : (
          <div className="flex-1 overflow-y-auto px-5 pb-5">
            <h1 className="px-3 py-2 font-serif text-[27px] text-blanco">{v.capitulo}</h1>
            {v.versiculos.map((t, i) => {
              const n = i + 1;
              const vivo = v.versiculoVivo === n;
              const listo = v.elegidos && n >= v.elegidos[0] && n <= v.elegidos[1];
              return (
                <div key={n} id={`v${n}`} onClick={(ev) => haz({ tipo: "clic", versiculo: n, extender: ev.shiftKey })}
                  className={cn("flex gap-4 rounded-lg px-3 py-[7px] hover:bg-caja2", (vivo || listo) && "bg-caja2")}>
                  <span className={cn("w-6 shrink-0 pt-[3px] text-right text-[13px] text-tenue", listo && "text-listo", vivo && "text-vivo")}>{n}</span>
                  <span className="flex-1 font-serif text-[17.5px] leading-[1.45]">{t}</span>
                  {(vivo || listo) && <span className={cn("pt-[3px] text-[13px] font-semibold", vivo ? "text-vivo" : "text-listo")}>{vivo ? "En vivo" : "Listo"}</span>}
                </div>
              );
            })}
          </div>
        )}
      </main>
      <aside className="flex flex-col gap-3 border-l border-linea bg-caja p-4">
        <p className={cn("text-sm font-semibold", enVivo ? "text-vivo" : "text-tenue")}>
          {enVivo ? `En vivo: ${v.citaViva ?? ""}` : v.presentando ? "En negro" : "Sin presentar"}
        </p>
        <div className="relative aspect-video overflow-hidden rounded-lg border border-linea"><CuadroDibujado cuadro={v.vivo} /></div>
        <div className="flex gap-2">
          <Button variant="outline" className="flex-1" disabled={!v.presentando && !v.hayProyector} onClick={() => haz({ tipo: "presentar" })}>{v.presentando ? "Terminar" : "Presentar"} <Kbd>F5</Kbd></Button>
          <Button variant="outline" className="flex-1" disabled={!v.presentando} onClick={() => haz({ tipo: "negro" })}><EyeOff />Negro</Button>
        </div>
        {!v.hayProyector && <p className="text-sm text-aviso">No hay proyector conectado: la iglesia no ve nada.</p>}
        {v.pregunta && (
          <div className="flex items-center gap-2 text-sm"><span className="flex-1">¿Terminar? Hay algo en vivo.</span>
            <Button size="sm" variant="outline" onClick={() => haz({ tipo: "cancelar" })}>No</Button>
            <Button size="sm" variant="outline" onClick={() => haz({ tipo: "confirmar" })}>Terminar</Button></div>
        )}
        {v.aviso && (v.hayProyector || !v.listo) && <p role="status" className="text-sm text-aviso">{v.aviso}</p>}
        <div className="mt-auto">
          <p className={cn("text-sm font-semibold", v.listo ? "text-listo" : "text-tenue")}>{v.listo ? `Listo: ${v.listo[0]}` : "Nada listo"}</p>
          {v.listo && <div className="relative mt-2 aspect-video w-52 overflow-hidden rounded-lg border border-linea"><CuadroDibujado cuadro={v.listo[1]} /></div>}
          <Button size="lg" className="mt-3 w-full" disabled={!v.listo || !v.hayProyector} onClick={() => haz({ tipo: "enter" })}>Mandar al proyector</Button>
        </div>
      </aside>
    </div>
  );
}

createRoot(document.getElementById("raiz")!).render(<Panel />);
