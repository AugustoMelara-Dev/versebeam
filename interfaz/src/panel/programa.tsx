import { cn } from "cn";
import {
  AlarmClock, ArrowDown, ArrowUp, ArrowUpCircle, CalendarCheck, Church, CircleDashed, ClipboardPaste, EllipsisVertical, FolderOpen, LayoutList, ListPlus,
  Megaphone, Paperclip, PanelLeftClose, Pencil, Plus, RotateCcw, Save, Search, Trash2, TriangleAlert, UsersRound, X,
} from "lucide-react";
import { MAC } from "@/teclas";
import { type KeyboardEvent, memo, useDeferredValue, useEffect, useRef } from "react";
import { Button } from "@/components/ui/button";
import { Menu, Opcion, Raya } from "@/components/ui/menu";
import { type Estado, type Fila as LaFila, haz, medir, type Seccion as LaSeccion, urlDe, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { type Arrastre, usarArrastre } from "./arrastre";
import { ELIGE } from "./clics";
import { abrir } from "./dialogos";
import { AvisoSemana } from "./semana";
import { alBuscador, BotonDibujo, duracion, fecha, hoy, Icono, nombre, Titulo } from "./piezas";

/** Qué dice una fila de sí misma. */
const comoEsta = (e: Estado, id: number) =>
  e.vivo?.fila === id ? (e.negro ? "negro" : "vivo") : e.listo?.fila === id ? "listo" : e.momento && e.ultimo === id ? "momento" : "";

/** Una fila movida con el teclado sigue con el foco, aunque cambie de sección. */
let conFoco: number | null = null;

const Fila = memo(function Fila({ f, seccion, marca }: { f: LaFila; seccion: number; marca: boolean }) {
  const como = usarDe("estado", (e) => comoEsta(e, f.id));
  const resalta = como === "vivo" || como === "listo" || como === "momento";
  // Lo que ya está en vivo se sigue viendo aunque el archivo se borre.
  const falta = (f.noEsta || f.roto) && como !== "vivo";
  const corregible = f.clase === "aviso" || f.clase === "cuenta" || f.clase === "momento";
  const corregir = () => abrir({ que: f.clase as "aviso" | "cuenta" | "momento", seccion, fila: f });
  const llenar = () => { haz({ tipo: "llenarMomento", id: f.id }); alBuscador(); };
  const estado = falta ? t(f.noEsta ? "programa.no_esta" : "programa.no_abre_fila") : como ? t({ vivo: "monitor.en_vivo", listo: "estado.listo", negro: "estado.en_negro", momento: "momento.ahora" }[como]) : duracion(f);
  const tecla = (ev: KeyboardEvent) => {
    const paso = { ArrowUp: -1, ArrowDown: 1 }[ev.key];
    if (ev.target !== ev.currentTarget) return;
    if (ev.key === "Delete" || (MAC && ev.key === "Backspace")) {
      // El foco pasa a la de al lado: se pueden quitar varias seguidas.
      const filas = [...document.querySelectorAll<HTMLElement>("[data-fila]")];
      const i = filas.indexOf(ev.currentTarget as HTMLElement);
      const otra = filas[i + 1] ?? filas[i - 1];
      if (otra) conFoco = Number(otra.dataset.fila);
      else alBuscador();
      haz({ tipo: "quitar", id: f.id });
    } else if (ev.key === "F2" && corregible) corregir();
    // Con algo escrito, Ctrl L agrega eso, como en todos lados.
    else if (f.clase === "momento" && (ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "l" && !document.querySelector<HTMLInputElement>("[data-buscador]")?.value) llenar();
    else if (ev.altKey && paso) {
      conFoco = f.id;
      haz({ tipo: "correr", id: f.id, paso });
    }
    else return;
    ev.preventDefault();
  };
  return (
    <div
      {...ELIGE} data-fila={f.id} data-titulo={nombre(f)} tabIndex={0} role="button"
      aria-label={[nombre(f), f.clase === "momento" && f.detalle, f.turnos && t("turnos.corto"), estado].filter(Boolean).join(", ")}
      aria-current={como === "vivo" || como === "momento" || undefined}
      onClick={() => { haz({ tipo: "tocarFila", id: f.id }); alBuscador(); }} onKeyDown={tecla}
      className={cn(
        "group/fila relative flex h-9 items-center gap-2.5 rounded-lg border border-transparent px-2.5 outline-none hover:bg-caja2 focus-visible:border-celeste",
        resalta && "bg-caja2",
      )}
    >
      {marca && <i className="absolute inset-x-1 -top-[2px] h-[3px] rounded-full bg-celeste" />}
      {resalta && <i className={cn("absolute inset-y-2 left-0 w-[3px] rounded-full", { vivo: "bg-vivo", listo: "bg-listo", momento: "bg-blanco" }[como])} />}
      {falta ? <TriangleAlert className="size-4 shrink-0 text-aviso" strokeWidth={1.75} /> : <Icono clase={f.clase} />}
      <span className={cn("flex-1 truncate", resalta ? "text-blanco" : "text-tinta")}><Titulo cosa={f} />
        {f.detalle && f.clase === "momento" && <span className="ml-2 text-sm text-tenue">{f.detalle}</span>}
      </span>
      {f.turnos && <UsersRound className="size-4 shrink-0 text-tenue group-hover/fila:hidden group-focus/fila:hidden" strokeWidth={1.75} aria-hidden />}
      <span className="hidden shrink-0 items-center group-hover/fila:flex group-focus/fila:flex">
        {f.turnos !== null && <BotonDibujo icono={UsersRound} nombre={t("turnos")} aria-pressed={f.turnos} tabIndex={-1} className="size-6 aria-pressed:text-blanco" onClick={(ev) => { ev.stopPropagation(); haz({ tipo: "porTurnos", id: f.id }); alBuscador(); }} />}
        {f.clase === "momento" && <BotonDibujo icono={Search} nombre={t("momento.llenar")} tecla="Ctrl L" tabIndex={-1} className="size-6" onClick={(ev) => { ev.stopPropagation(); llenar(); }} />}
        {corregible && <BotonDibujo icono={Pencil} nombre={t("programa.corregir")} tecla="F2" tabIndex={-1} className="size-6" onClick={(ev) => { ev.stopPropagation(); corregir(); }} />}
        <BotonDibujo icono={X} nombre={t("programa.quitar")} tecla={t("tecla.supr")} tabIndex={-1} className="-mr-1 size-6" onClick={(ev) => { ev.stopPropagation(); haz({ tipo: "quitar", id: f.id }); }} />
      </span>
      <span
        className={cn("shrink-0 text-[13px] tabular-nums empty:hidden", (!como || como === "momento") && !falta && "group-hover/fila:hidden group-focus/fila:hidden", falta ? "text-aviso" : {
          vivo: "font-semibold text-vivo-letra", listo: "font-semibold text-listo", negro: "text-tenue", momento: "font-semibold text-blanco", "": "text-tenue",
        }[como])}
      >
        {estado}
      </span>
    </div>
  );
}, (a, b) => a.seccion === b.seccion && a.marca === b.marca && JSON.stringify(a.f) === JSON.stringify(b.f));

/** Todo lo que se puede sumar a una sección. */
function Sumar({ seccion }: { seccion: number }) {
  return (
    <>
      <Opcion icono={Search} tecla="Ctrl L" onSelect={() => haz({ tipo: "comoAgregar", seccion })}>{t("agregar.buscando")}</Opcion>
      <Opcion icono={Paperclip} onSelect={() => haz({ tipo: "agregarArchivos", seccion })}>{t("agregar.archivos")}</Opcion>
      <Opcion icono={Megaphone} onSelect={() => abrir({ que: "aviso", seccion })}>{t("agregar.aviso")}</Opcion>
      <Opcion icono={AlarmClock} onSelect={() => abrir({ que: "cuenta", seccion })}>{t("agregar.cuenta")}</Opcion>
      <Opcion icono={CircleDashed} onSelect={() => abrir({ que: "momento", seccion })}>{t("agregar.momento")}</Opcion>
      <Opcion icono={ClipboardPaste} onSelect={() => abrir({ que: "citas", seccion })}>{t("agregar.citas")}</Opcion>
      <Opcion icono={Church} onSelect={() => haz({ tipo: "agregarPortada", seccion })}>{t("agregar.portada")}</Opcion>
    </>
  );
}

function Seccion({ s, k, cuantas, arrastre }: { s: LaSeccion; k: number; cuantas: number; arrastre: Arrastre | null }) {
  const aca = arrastre?.seccion === k;
  return (
    <section data-seccion={k} className="group/seccion mb-4">
      <h2 className="flex h-8 items-center gap-1 pl-2.5 text-sm font-semibold text-blanco">
        <span className="truncate">{s.nombre}</span>
        <span className="flex-1 shrink-0 font-normal tabular-nums text-tenue">{s.hora}</span>
        <Menu align="end" boton={<Button variant="ghost" size="icon-sm" className="size-7" aria-label={t("agregar.a", s.nombre)}><Plus strokeWidth={1.75} /></Button>}>
          <Sumar seccion={k} />
        </Menu>
        <Menu align="end" boton={<Button variant="ghost" size="icon-sm" className="-ml-1 size-7" aria-label={t("seccion.opciones", s.nombre)}><EllipsisVertical strokeWidth={1.75} /></Button>}>
          <Opcion icono={Pencil} onSelect={() => abrir({ que: "seccion", seccion: k })}>{t("seccion.cambiar")}</Opcion>
          <Opcion icono={ArrowUp} disabled={k === 0} onSelect={() => haz({ tipo: "moverSeccion", seccion: k, paso: -1 })}>{t("seccion.subir")}</Opcion>
          <Opcion icono={ArrowDown} disabled={k === cuantas - 1} onSelect={() => haz({ tipo: "moverSeccion", seccion: k, paso: 1 })}>{t("seccion.bajar")}</Opcion>
          <Raya />
          <Opcion icono={Trash2} disabled={cuantas === 1} onSelect={() => haz({ tipo: "quitarSeccion", seccion: k })}>{t("seccion.quitar")}</Opcion>
        </Menu>
      </h2>
      {s.filas.map((f) => <Fila key={f.id} f={f} seccion={k} marca={aca && arrastre.antesDe === f.id} />)}
      {!s.filas.length && !aca && <p className="px-2.5 text-sm text-tenue">{t("seccion.vacia")}</p>}
      {aca && arrastre.antesDe === null && <i className="mx-1 -mt-px block h-[3px] rounded-full bg-celeste" />}
    </section>
  );
}

/** Mide de a uno los videos y audios que todavía no se sabe cuánto duran. */
function Medidor({ programa }: { programa: LaSeccion[] }) {
  const fallaron = useRef(new Set<string>());
  const fila = programa.flatMap((s) => s.filas).find((f) => f.medir && !fallaron.current.has(f.medir));
  const id = fila?.medir;
  const video = fila?.clase === "video";
  useEffect(() => {
    if (!id) return;
    const v = document.createElement("video");
    const cerrar = () => { v.onerror = null; v.removeAttribute("src"); v.load(); };
    v.preload = "metadata";
    v.onloadedmetadata = () => {
      fallaron.current.add(id);
      // Sin con qué abrir la imagen (HEVC en Windows) se oye y no se ve.
      if (video && !v.videoWidth) medir({ tipo: "roto", id });
      else if (Number.isFinite(v.duration)) medir({ tipo: "duracion", id, segundos: v.duration });
      cerrar();
    };
    v.onerror = () => { fallaron.current.add(id); medir({ tipo: "roto", id }); cerrar(); };
    v.src = urlDe(id);
    return cerrar;
  }, [id]);
  return null;
}

/** Con el programa vacío, lo más útil es el de la última vez. */
export function Repetir() {
  const guardados = usar("guardados");
  useEffect(() => haz({ tipo: "verGuardados" }), []);
  const ultimo = guardados?.[0]?.[0];
  if (!ultimo) return null;
  return (
    <Button variant="outline" className="justify-start" onClick={() => haz({ tipo: "abrirPrograma", nombre: ultimo })}>
      <RotateCcw strokeWidth={1.75} /><span className="truncate">{t("programa.repetir", fecha(ultimo))}</span>
    </Button>
  );
}

/** Las partes de un culto, ya en orden. */
export const ConPlantilla = () => (
  <Button variant="outline" className="h-auto min-h-[38px] justify-start py-1.5 text-left leading-tight whitespace-normal" onClick={() => abrir({ que: "plantillas" })}><LayoutList strokeWidth={1.75} /><span>{t("plantillas")}</span></Button>
);

/** Hay una versión nueva del programa. */
export function Novedad() {
  const novedad = usarDe("estado", (e) => e.novedad);
  if (!novedad) return null;
  return (
    <Button variant="outline" className="justify-start" onClick={() => haz({ tipo: "actualizar" })}>
      <ArrowUpCircle strokeWidth={1.75} /><span className="truncate">{t("version.instalar", novedad)}</span>
    </Button>
  );
}

/** Lo que entra de sobra en la primera pantalla. */
const comienzo = (p: LaSeccion[], van = 40) =>
  p.map((s) => {
    const filas = s.filas.slice(0, Math.max(0, van));
    van -= s.filas.length;
    return { ...s, filas };
  });

/** El programa está a la vista si se lo pidió, o si ya tiene algo. */
export function usarALaVista() {
  const pedido = usarDe("ajustes", (a) => a.verPrograma);
  const tiene = usarDe("programa", (p) => p.some((s) => s.filas.length > 0));
  // Vaciarlo no lo cierra en la cara.
  const hubo = useRef(false);
  if (tiene) hubo.current = true;
  return pedido ?? (tiene || hubo.current);
}

export function Programa() {
  // Una lista larga se dibuja después de lo demás, y sin frenar una tecla: al
  // abrir, primero se puede escribir.
  const entero = usar("programa");
  const programa = useDeferredValue(entero, comienzo(entero));
  const seccion = usarDe("estado", (e) => e.seccion);
  const enVivo = usarDe("estado", (e) => e.vivo?.fila ?? null);
  const listo = usarDe("estado", (e) => e.listo?.fila ?? null);
  const caja = useRef<HTMLDivElement>(null);
  const arrastre = usarArrastre(caja);
  const vacio = programa.every((s) => !s.filas.length);
  useEffect(() => {
    // Con dos flechas seguidas la lista cambia dos veces: el foco se cuida
    // hasta que esté en otro lado.
    if (conFoco === null || document.activeElement?.closest(`[data-fila="${conFoco}"]`)) return;
    if (document.activeElement === document.body) caja.current?.querySelector<HTMLElement>(`[data-fila="${conFoco}"]`)?.focus();
    else conFoco = null;
  }, [programa]);
  // Lo que está listo, o en vivo, se tiene que ver en la lista.
  const momento = usarDe("estado", (e) => (e.momento ? e.ultimo : null));
  const ver = listo ?? momento ?? enVivo;
  useEffect(() => {
    if (ver !== null) caja.current?.querySelector(`[data-fila="${ver}"]`)?.scrollIntoView({ block: "nearest" });
  }, [ver]);

  return (
    <aside className="flex flex-col border-r border-linea bg-caja" aria-label={t("programa")}>
      <header className="flex h-11 shrink-0 items-center gap-2 border-b border-linea pr-2 pl-5">
        <h2 className="flex-1 truncate font-semibold text-blanco">{hoy()}</h2>
        <BotonDibujo icono={PanelLeftClose} nombre={t("programa.esconder")} onClick={() => haz({ tipo: "verPrograma", si: false })} />
      </header>
      <div ref={caja} className="flex-1 overflow-y-auto p-3">
        {programa.map((s, k) => <Seccion key={k} s={s} k={k} cuantas={programa.length} arrastre={arrastre} />)}
      </div>
      <div className="grid gap-2 border-t border-linea p-3">
        <Novedad />
        <AvisoSemana />
        {vacio && <><ConPlantilla /><Repetir /></>}
        <div className="flex gap-2">
          <Menu align="start" side="top" boton={<Button variant="outline" className="flex-1 justify-start"><ListPlus strokeWidth={1.75} />{t("agregar")}</Button>}>
            <Sumar seccion={seccion} />
            <Raya />
            <Opcion icono={CalendarCheck} onSelect={() => abrir({ que: "semana" })}>{t("semana")}</Opcion>
            <Opcion icono={ListPlus} onSelect={() => abrir({ que: "seccion", seccion: null })}>{t("agregar.seccion")}</Opcion>
          </Menu>
          <Menu align="end" side="top" boton={<Button variant="outline" size="icon" aria-label={t("programa.opciones")}><EllipsisVertical strokeWidth={1.75} /></Button>}>
            <Opcion icono={FolderOpen} onSelect={() => abrir({ que: "abrir" })}>{t("programa.abrir")}</Opcion>
            <Opcion icono={LayoutList} onSelect={() => abrir({ que: "plantillas" })}>{t("plantillas")}</Opcion>
            <Opcion icono={Save} disabled={vacio} onSelect={() => abrir({ que: "guardar" })}>{t("programa.guardar")}</Opcion>
            <Raya />
            <Opcion icono={Trash2} disabled={vacio} onSelect={() => haz({ tipo: "vaciarPrograma" })}>{t("programa.vaciar")}</Opcion>
          </Menu>
        </div>
      </div>
      {arrastre && (
        <div className="pointer-events-none fixed z-50 max-w-60 truncate rounded-lg border border-celeste bg-caja2 px-3 py-1.5 text-blanco" style={{ left: arrastre.x + 12, top: arrastre.y - 16 }}>
          {arrastre.titulo}
        </div>
      )}
      <Medidor programa={programa} />
    </aside>
  );
}
