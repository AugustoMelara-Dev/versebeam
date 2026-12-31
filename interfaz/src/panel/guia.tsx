// La primera vez: la iglesia, el fondo, el proyector y una práctica que no
// toca el proyector de verdad.
import { cn } from "cn";
import { Check, FolderOpen, MonitorCheck, MonitorX } from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialogo } from "@/components/ui/dialogo";
import { CuadroDibujado } from "@/cuadro";
import { type Accion, type Ajustes, type Estado, haz, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { FondoPropio, Logo, Nombre, PortadaVacia } from "./ajustes";
import { Monitor } from "./piezas";

const PASOS = ["guia.iglesia", "guia.fondo", "guia.pantallas", "guia.practica"];
const cerrar = () => haz({ tipo: "cerrarGuia" });

function Fondo({ a, e }: { a: Ajustes; e: Estado }) {
  const fondos = [["lamina", "fondo.lamina", "guia.fondo.lamina"], ["oscuro", "fondo.oscuro", "guia.fondo.oscuro"], ["claro", "fondo.claro", "guia.fondo.claro"], ...(e.tienePropio ? [["propio", "fondo.propio", "guia.fondo.elegido"]] : [])] as [string, string, string][];
  return (
    <>
      <div className="flex flex-col gap-1.5">
        {fondos.map(([clave, nombre, que]) => (
          <button
            key={clave} type="button" aria-pressed={e.fondo === clave} onClick={() => haz({ tipo: "elegirFondo", fondo: clave })}
            className="flex h-12 items-center gap-3 rounded-lg border border-linea2 px-3.5 text-left hover:border-gris hover:bg-caja2 aria-pressed:border-celeste"
          >
            <span className="w-20 font-semibold text-blanco">{t(nombre)}</span><span className="flex-1 truncate text-tenue">{t(que)}</span>
            {e.fondo === clave && <Check className="size-4 text-celeste" />}
          </button>
        ))}
      </div>
      <p className="mt-2 text-sm text-tenue">{t("guia.fondo.propio")}</p>
      <FondoPropio a={a} />
    </>
  );
}

/** La carpeta con las letras y los audios que ya tiene la iglesia. */
function Himnario({ a }: { a: Ajustes }) {
  const h = a.himnario;
  return (
    <div className="mt-1">
      <p className="text-sm text-tinta">{t("guia.himnario")}</p>
      <p className="mt-0.5 mb-2 text-sm text-tenue">{h ? t("himnario.tiene", h.letras, h.audios) : t("guia.himnario.ayuda")}</p>
      <Button variant="outline" onClick={() => haz({ tipo: "elegirHimnario" })}><FolderOpen strokeWidth={1.75} />{t(h ? "himnario.otra" : "himnario.elegir")}</Button>
    </div>
  );
}

function Pantallas({ a, e }: { a: Ajustes; e: Estado }) {
  const p = a.pantallas.find((x) => x.proyector && !x.panel);
  const bien = !!p && !e.duplicadas;
  const I = bien ? MonitorCheck : MonitorX;
  return (
    <div className={cn("rounded-xl border p-5", bien ? "border-listo/60" : "border-linea2")}>
      <I className={cn("size-8", bien ? "text-listo" : "text-tenue")} strokeWidth={1.5} />
      <p className="mt-3 font-semibold text-blanco">
        {e.duplicadas ? t("pantallas.duplicadas") : p ? t("guia.pantallas.lista", p.ancho, p.alto) : t("guia.pantallas.una")}
      </p>
      <p className="mt-1 text-tenue">{t(e.duplicadas ? "guia.pantallas.duplicadas" : p ? "guia.pantallas.lista_ayuda" : "guia.pantallas.una.ayuda")}</p>
      {e.duplicadas && <Button variant="outline" className="mt-4" onClick={() => haz({ tipo: "extender" })}>{t("confirmar.extender")}</Button>}
    </div>
  );
}

const TAREAS = ["guia.practica.escribir", "guia.practica.enter", "guia.practica.flecha", "guia.practica.esc"];

function Practica() {
  const g = usar("guia");
  const campo = useRef<HTMLInputElement>(null);
  const practicar = (accion: Accion) => haz({ tipo: "practicar", accion });
  const consulta = g?.consulta ?? "";
  useEffect(() => {
    if (campo.current && !consulta) campo.current.value = "";
  }, [consulta, g?.hechas]);
  const tecla = (ev: KeyboardEvent) => {
    const accion = ({ Enter: { tipo: "enter" }, ArrowDown: { tipo: "paso", paso: 1 }, ArrowUp: { tipo: "paso", paso: -1 }, Escape: { tipo: "escape" } } as Record<string, Accion>)[ev.key];
    if (!accion) return;
    // Esc acá es parte de la práctica: no cierra la guía.
    ev.preventDefault();
    ev.stopPropagation();
    if (!ev.repeat) practicar(accion);
  };
  const hechas = g?.hechas ?? 0;
  return (
    <>
      <input
        ref={campo} autoFocus spellCheck={false} autoComplete="off" aria-label={t("buscar.que")} placeholder="jn316" onKeyDown={tecla}
        onChange={(ev) => practicar({ tipo: "escribir", texto: ev.target.value })}
        className="h-[42px] w-full rounded-xl border border-linea2 bg-negro px-3.5 font-mono text-blanco outline-none select-text placeholder:text-tenue focus:border-celeste"
      />
      <ol className="mt-1 flex flex-col gap-1">
        {TAREAS.map((clave, i) => (
          <li key={clave} aria-current={i === hechas ? "step" : undefined} className={cn("flex h-10 items-center gap-3 rounded-lg px-2", i === hechas ? "text-blanco" : "text-tenue")}>
            <span className={cn("flex size-6 items-center justify-center rounded-full border text-[13px]", i < hechas ? "border-listo text-listo" : i === hechas ? "border-celeste text-celeste" : "border-linea2")}>
              {i < hechas ? <Check className="size-3.5" /> : i + 1}
            </span>
            {t(clave)}
          </li>
        ))}
      </ol>
      {hechas === 4 && <p role="status" className="px-2 font-semibold text-blanco">{t("guia.practica.listo")}</p>}
    </>
  );
}

function Muestra({ paso, a }: { paso: number; a: Ajustes }) {
  const g = usar("guia");
  if (paso === 2) return null;
  const cuadro = paso === 0 ? a.portada : paso === 1 ? a.muestra : (g?.cuadro ?? null);
  return (
    <div className="flex-1">
      <p className="mb-2 text-sm text-tenue">{t(paso === 3 ? "guia.de_mentira" : "guia.asi_se_ve")}</p>
      <Monitor><CuadroDibujado cuadro={cuadro} />{paso === 0 && <PortadaVacia cuadro={cuadro} />}</Monitor>
    </div>
  );
}

export function Guia() {
  const abierta = usarDe("guia", (g) => g !== null);
  return abierta ? <Abierta /> : null;
}

function Abierta() {
  const [paso, ir] = useState(0);
  const a = usar("ajustes");
  const e = usar("estado");
  const ultimo = paso === PASOS.length - 1;
  return (
    <Dialogo titulo={t(PASOS[paso]!)} ayuda={t(ultimo ? "guia.practica.teclas" : `${PASOS[paso]}.ayuda`)} alCerrar={cerrar} sinX onEscapeKeyDown={(ev) => ev.preventDefault()} className="h-[600px] w-[1000px]">
      <div className="flex min-h-0 flex-1 gap-9 px-6 py-5">
        <div className="-m-1 flex w-[410px] shrink-0 flex-col gap-3 overflow-y-auto p-1">
          {paso === 0 && <><Nombre a={a} autoFocus /><p className="mt-1 text-sm text-tinta">{t("guia.logo")}</p><Logo a={a} /><Himnario a={a} /></>}
          {paso === 1 && <Fondo a={a} e={e} />}
          {paso === 2 && <Pantallas a={a} e={e} />}
          {paso === 3 && <Practica />}
          {e.aviso?.problema && <p role="alert" className="text-sm text-aviso">{e.aviso.texto}</p>}
        </div>
        <Muestra paso={paso} a={a} />
      </div>
      <footer className="flex shrink-0 items-center gap-2 border-t border-linea px-6 py-4">
        <Button variant="ghost" className="-ml-3" onClick={cerrar}>{t("guia.saltar")}</Button>
        <span className="flex-1 text-center text-sm text-tenue">{t("guia.paso", paso + 1, PASOS.length)}</span>
        {paso > 0 && <Button variant="outline" onClick={() => ir(paso - 1)}>{t("guia.atras")}</Button>}
        <Button onClick={() => (ultimo ? cerrar() : ir(paso + 1))}>{t(ultimo ? "guia.empezar" : "guia.siguiente")}</Button>
      </footer>
    </Dialogo>
  );
}
