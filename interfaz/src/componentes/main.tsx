// La colección de componentes, con todos sus estados a la vista. Es interna:
// se arma con `pnpm navegador` y no va en el programa.
import { cn } from "cn";
import { Copy, Music, Pencil, Plus, Trash2, X } from "lucide-react";
import { type ReactNode, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { Button } from "@/components/ui/button";
import { Campo, CampoLargo, Elegir, Interruptor } from "@/components/ui/campo";
import { Botones, Cuerpo, Dialogo } from "@/components/ui/dialogo";
import { Kbd } from "@/components/ui/kbd";
import { Eleccion, Menu, Opcion, Raya, Titulo } from "@/components/ui/menu";
import { Slider } from "@/components/ui/slider";
import { Pista, Pistas } from "@/components/ui/tooltip";
import type { TipoCosa } from "@/nucleo";
import { BotonDibujo, Icono, Monitor, Senal } from "@/panel/piezas";
import { elegirIdioma } from "@/textos";

/** Copia las reglas de «encima», «apretado» y «foco» a una clase, para verlas
 *  todas juntas y quietas. */
function forzarEstados() {
  const css = [...document.styleSheets].flatMap((s) => [...s.cssRules].map((r) => r.cssText)).join("\n");
  const e = document.createElement("style");
  e.textContent = css
    .replace(/(?<!\\):hover/g, ":is(:hover,.es-encima)")
    .replace(/(?<!\\):active/g, ":is(:active,.es-apretado)")
    .replace(/(?<!\\):focus-visible/g, ":is(:focus-visible,.es-foco)")
    .replace(/(?<!\\):focus(?![-\w])/g, ":is(:focus,.es-foco)");
  document.head.append(e);
}

const Grupo = ({ titulo, children }: { titulo: string; children: ReactNode }) => (
  <section className="border-t border-linea py-7">
    <h2 className="mb-4 font-serif text-[22px] text-blanco">{titulo}</h2>
    {children}
  </section>
);

const Caso = ({ que, children }: { que: string; children: ReactNode }) => (
  <div className="flex flex-col items-start gap-2"><span className="text-[13px] text-tenue">{que}</span>{children}</div>
);

const ESTADOS = [["normal", ""], ["encima", "es-encima"], ["foco", "es-foco"], ["apretado", "es-encima es-apretado"]] as const;
const COLORES = [
  ["negro", "fondo"], ["caja", "columnas y diálogos"], ["caja2", "encima, elegido"], ["caja3", "apretado"], ["linea", "divisiones"], ["linea2", "bordes"],
  ["gris", "íconos, apagado"], ["tenue", "ayudas"], ["tinta", "texto"], ["blanco", "acción, título"], ["celeste", "foco y elegido"],
  ["listo", "listo para mandar"], ["vivo", "en vivo"], ["aviso", "un problema"],
];
const CLASES: TipoCosa[] = ["biblia", "himno", "cancion", "aviso", "video", "audio", "imagen", "pdf", "cuenta", "portada"];

function Coleccion() {
  const [si, poner] = useState(true);
  const [v, mover] = useState(62);
  const [cual, elegir] = useState<"a" | "b">("a");
  const [abierto, abrir] = useState(false);
  return (
    <Pistas>
      <div className="h-full overflow-y-auto"><div className="mx-auto max-w-[1120px] px-8 py-8">
        <h1 className="font-serif text-[34px] text-blanco">Componentes</h1>
        <p className="mb-7 text-tenue">Las piezas del panel y todos sus estados.</p>

        <Grupo titulo="Colores">
          <div className="grid grid-cols-7 gap-3">
            {COLORES.map(([c, que]) => (
              <div key={c}><div className="h-14 rounded-lg border border-linea" style={{ background: `var(--${c})` }} /><p className="mt-1.5 text-blanco">{c}</p><p className="text-[13px] text-tenue">{que}</p></div>
            ))}
          </div>
        </Grupo>

        <Grupo titulo="Letra">
          <p className="font-serif text-[27px] text-blanco">Source Serif 4, para la Biblia y los títulos</p>
          <p className="mt-1">Source Sans 3, para el panel. 0123456789, 12:45</p>
          <p className="mt-1 font-mono text-[15px]">jn316, h331, Ctrl L</p>
        </Grupo>

        <Grupo titulo="Botones">
          <div className="grid grid-cols-[110px_repeat(5,1fr)] items-center gap-x-3 gap-y-3">
            <span />{[...ESTADOS.map(([n]) => n), "apagado"].map((n) => <span key={n} className="text-[13px] text-tenue">{n}</span>)}
            {(["default", "outline", "ghost"] as const).map((tipo) => (
              <div key={tipo} className="contents">
                <span className="text-tinta">{{ default: "Acción", outline: "Otro", ghost: "Discreto" }[tipo]}</span>
                {ESTADOS.map(([n, c]) => <div key={n}><Button variant={tipo} className={c}><Plus />Agregar</Button></div>)}
                <div><Button variant={tipo} disabled><Plus />Agregar</Button></div>
              </div>
            ))}
            <span className="text-tinta">Dibujo</span>
            {ESTADOS.map(([n, c]) => <div key={n}><Button variant="ghost" size="icon-sm" className={c} aria-label="Copiar"><Copy /></Button></div>)}
            <div><Button variant="ghost" size="icon-sm" disabled aria-label="Copiar"><Copy /></Button></div>
            <span className="text-tinta">Encendido</span>
            <div><Button variant="outline" aria-pressed>Negro</Button></div>
          </div>
          <Button size="lg" className="mt-5 w-80">Mandar al proyector <Kbd className="border-negro/30 bg-transparent text-negro">Enter</Kbd></Button>
        </Grupo>

        <Grupo titulo="Campos">
          <div className="grid grid-cols-3 gap-x-6 gap-y-5">
            <Campo nombre="Vacío" placeholder="Iglesia Central" />
            <Campo nombre="Encima" className="es-encima" defaultValue="Iglesia Central" />
            <Campo nombre="Foco" className="es-foco" defaultValue="Iglesia Central" />
            <Campo nombre="Con ayuda" ayuda="No sale en el proyector." defaultValue="Bienvenida" />
            <Campo nombre="Con un error" error="Falta el nombre." />
            <Campo nombre="Apagado" disabled defaultValue="Iglesia Central" />
            <CampoLargo nombre="Largo" rows={3} className="font-serif text-[17px]" defaultValue={"Una letra\n\nOtra letra"} />
            <div className="flex flex-col gap-1">
              <Interruptor nombre="Encendido" si={si} alCambiar={poner} />
              <Interruptor nombre="Apagado" si={!si} alCambiar={(x) => poner(!x)} />
              <Interruptor nombre="No se puede" si={false} disabled alCambiar={() => {}} />
            </div>
            <Caso que="Una de pocas"><Elegir nombre="Letra" valor={cual} alElegir={elegir} opciones={[["a", "Clásica"], ["b", "Moderna"]]} className="w-full" /></Caso>
          </div>
        </Grupo>

        <Grupo titulo="Deslizadores">
          <div className="grid grid-cols-5 gap-6">
            <Caso que="normal"><Slider value={v} alMover={mover} aria-label="Volumen" /></Caso>
            <Caso que="encima"><Slider value={v} alMover={mover} aria-label="Volumen" className="[&_[role=slider]]:ring-4 [&_[role=slider]]:ring-blanco/15" /></Caso>
            <Caso que="foco"><Slider value={v} alMover={mover} aria-label="Volumen" className="[&_[role=slider]]:outline-2 [&_[role=slider]]:outline-celeste" /></Caso>
            <Caso que="en cero"><Slider value={0} alMover={() => {}} aria-label="Volumen" /></Caso>
            <Caso que="apagado"><Slider value={40} disabled alMover={() => {}} aria-label="Volumen" /></Caso>
          </div>
        </Grupo>

        <Grupo titulo="Teclas, señales y dibujos">
          <div className="flex flex-wrap items-center gap-x-6 gap-y-4">
            <span className="flex gap-2"><Kbd>Enter</Kbd><Kbd>Ctrl L</Kbd><Kbd>F8</Kbd></span>
            <Senal tipo="vivo" /><Senal tipo="listo" /><Senal tipo="nada" />
            {CLASES.map((c) => <Icono key={c} clase={c} className="text-tenue" />)}
          </div>
        </Grupo>

        <Grupo titulo="Fila del programa">
          <div className="grid w-[300px] gap-1.5">
            {[["normal", "", ""], ["encima", "bg-caja2", ""], ["foco", "border-celeste", ""], ["lista", "bg-caja2", "bg-listo"], ["en vivo", "bg-caja2", "bg-vivo"]].map(([n, c, raya]) => (
              <div key={n} className={cn("relative flex h-9 items-center gap-2.5 rounded-lg border border-transparent px-2.5", c)}>
                {raya && <i className={`absolute inset-y-2 left-0 w-[3px] rounded-full ${raya}`} />}
                <Icono clase="himno" /><span className="flex-1 text-tinta">Himno de ejemplo</span>
                <span className={`text-[13px] ${n === "lista" ? "font-semibold text-listo" : n === "en vivo" ? "font-semibold text-vivo-letra" : "text-tenue"}`}>{n}</span>
              </div>
            ))}
            <p className="px-2.5 text-sm text-tenue">Sin nada todavía</p>
          </div>
        </Grupo>

        <Grupo titulo="Menú, pista, diálogo y aviso">
          <div className="flex items-center gap-3">
            <Menu boton={<Button variant="outline">Abrir el menú</Button>}>
              <Titulo>Fondo</Titulo>
              <Eleccion si>Lámina</Eleccion>
              <Eleccion si={false}>Oscuro</Eleccion>
              <Raya />
              <Opcion icono={Pencil} tecla="F2">Corregir</Opcion>
              <Opcion icono={Trash2} disabled>Quitar</Opcion>
            </Menu>
            <Pista texto="Pone la pantalla en negro" tecla="F8"><Button variant="outline">Con una pista</Button></Pista>
            <BotonDibujo icono={Music} nombre="Música" />
            <Button variant="outline" onClick={() => abrir(true)}>Abrir el diálogo</Button>
          </div>
          <div className="mt-5 flex h-11 items-center gap-3 border-y border-linea text-sm text-tinta">
            «Himno de ejemplo» ya no está en el programa. <Button variant="outline" size="sm" className="h-7">Deshacer <Kbd>Ctrl Z</Kbd></Button>
          </div>
          <div className="flex h-11 items-center border-b border-linea text-sm text-aviso">No se pudo abrir «misionero.mp4». Mirá si el archivo sigue en su lugar.</div>
        </Grupo>

        <Grupo titulo="Monitor">
          <div className="grid grid-cols-3 gap-5">
            <Caso que="en vivo"><Monitor className="w-full border-vivo/60" /></Caso>
            <Caso que="listo"><Monitor className="w-full border-listo/60" /></Caso>
            <Caso que="con un problema">
              <Monitor className="w-full border-aviso/60"><div className="absolute inset-0 flex flex-col items-center justify-center bg-negro text-center"><p className="font-semibold text-aviso">Sin proyector</p><p className="text-sm">Conectá el cable: aparece solo.</p></div></Monitor>
            </Caso>
          </div>
        </Grupo>
      </div></div>
      {abierto && (
        <Dialogo titulo="Guardar este programa" ayuda="Con un nombre lo usás de modelo." alCerrar={() => abrir(false)}>
          <Cuerpo><Campo nombre="Nombre" autoFocus placeholder="Sábado de Santa Cena" /></Cuerpo>
          <Botones><Button variant="outline" onClick={() => abrir(false)}><X />Cancelar</Button><Button onClick={() => abrir(false)}>Guardar</Button></Botones>
        </Dialogo>
      )}
    </Pistas>
  );
}

elegirIdioma("es");
if (document.readyState === "complete") forzarEstados();
else addEventListener("load", forzarEstados);
createRoot(document.getElementById("raiz")!).render(<Coleccion />);
