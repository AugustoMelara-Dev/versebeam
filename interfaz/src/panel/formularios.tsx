// Los cuadros que se abren sobre el panel. Guardar es una orden a Rust: si
// algo está mal lo dice acá mismo y no se pierde lo escrito.
import { cn } from "cn";
import { Trash2, X } from "lucide-react";
import { type FormEvent, type ReactNode, useEffect, useMemo, useState } from "react";
import { Button } from "@/components/ui/button";
import { Campo, CampoLargo, Elegir, Interruptor } from "@/components/ui/campo";
import { Botones, Cuerpo, Dialogo } from "@/components/ui/dialogo";
import { Kbd } from "@/components/ui/kbd";
import { haz, type Orden, PLANTILLAS, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { cerrar, type Dialogo as Abierto, type Letra, usarDialogo } from "./dialogos";
import { fecha, hora } from "./piezas";
import { Celular, Plataforma } from "./lejos";
import { Semana } from "./semana";

/** Un formulario que se guarda con el botón, con Ctrl Enter o, en un campo de
 *  un renglón, con Enter. Los tres revisan lo mismo antes. */
function Formulario({ titulo, ayuda, guardar, orden, puede = true, ancho, izquierda, children }: {
  titulo: string; ayuda?: string; guardar: string; orden: () => Orden; puede?: boolean; ancho?: string; izquierda?: ReactNode; children: ReactNode;
}) {
  const problema = usarDe("estado", (e) => (e.aviso?.problema ? e.aviso.texto : null));
  // Esc se aprieta por costumbre: con algo escrito, el primero solo avisa.
  const [escrito, anotar] = useState(false);
  const [avisado, avisar] = useState(false);
  const enviar = (ev: FormEvent) => {
    ev.preventDefault();
    if (puede) haz(orden());
  };
  return (
    <Dialogo
      titulo={titulo} ayuda={ayuda} alCerrar={cerrar} className={ancho}
      onEscapeKeyDown={(ev) => { if (escrito && !avisado) { ev.preventDefault(); avisar(true); } }}
    >
      <form
        onSubmit={enviar} onInput={() => { anotar(true); avisar(false); }} className="flex min-h-0 flex-1 flex-col"
        onKeyDown={(ev) => { if (ev.key === "Enter" && (ev.ctrlKey || ev.metaKey)) { ev.preventDefault(); ev.currentTarget.requestSubmit(); } }}
      >
        <Cuerpo>{children}</Cuerpo>
        <Botones>
          {izquierda}
          <p role="alert" className="flex-1 text-sm text-aviso">{avisado ? t("formulario.se_pierde") : problema}</p>
          <Button type="button" variant="outline" onClick={cerrar}>{t("cancelar")}</Button>
          <Button type="submit" disabled={!puede}>{guardar}</Button>
        </Botones>
      </form>
    </Dialogo>
  );
}

function CancionForm({ antes }: { antes: Letra | null }) {
  const [c, poner] = useState<Letra>(antes ?? { titulo: "", autor: "", letra: "", pie: true });
  const [borrar, preguntar] = useState(false);
  const cambiar = (x: Partial<Letra>) => poner({ ...c, ...x });
  // Lo mismo que hace el núcleo, para verlo mientras se escribe: un renglón en
  // blanco separa pantallas.
  const pantallas = useMemo(() => c.letra.trim().split(/\n\s*\n/).filter((p) => p.trim()).length, [c.letra]);
  if (borrar)
    return (
      <Dialogo titulo={t("cancion.borrar_cual", antes!.titulo)} ayuda={t("cancion.borrar_ayuda")} alCerrar={() => preguntar(false)}>
        <Botones className="mt-4">
          <Button variant="outline" onClick={() => preguntar(false)}>{t("cancelar")}</Button>
          <Button onClick={() => { haz({ tipo: "borrarCancion", titulo: antes!.titulo }); }}>{t("cancion.borrar")}</Button>
        </Botones>
      </Dialogo>
    );
  return (
    <Formulario
      titulo={t(antes ? "cancion.corregir" : "cancion.nueva")} guardar={t("guardar")} ancho="w-[640px]"
      puede={!!c.titulo.trim() && !!c.letra.trim()} orden={() => ({ tipo: "guardarCancion", antes: antes?.titulo ?? null, ...c })}
      izquierda={antes && <Button type="button" variant="ghost" onClick={() => preguntar(true)}><Trash2 strokeWidth={1.75} />{t("cancion.borrar")}</Button>}
    >
      <div className="grid grid-cols-2 gap-4">
        <Campo nombre={t("cancion.titulo")} value={c.titulo} onChange={(ev) => cambiar({ titulo: ev.target.value })} autoFocus />
        <Campo nombre={t("cancion.autor")} value={c.autor} onChange={(ev) => cambiar({ autor: ev.target.value })} />
      </div>
      <CampoLargo
        nombre={<span className="flex justify-between">{t("cancion.letra")}<span className="text-tenue">{pantallas > 0 && t(pantallas === 1 ? "cancion.una_pantalla" : "cancion.pantallas", pantallas)}</span></span>}
        ayuda={t("cancion.letra_ayuda")} rows={12} className="font-serif text-[17px]" value={c.letra} onChange={(ev) => cambiar({ letra: ev.target.value })}
      />
      <Interruptor nombre={t("cancion.con_pie")} si={c.pie} alCambiar={(pie) => cambiar({ pie })} />
    </Formulario>
  );
}

function AvisoForm({ d }: { d: Extract<Abierto, { que: "aviso" | "cuenta" | "momento" }> }) {
  const [titulo, ponerTitulo] = useState(d.fila?.titulo ?? "");
  const [texto, ponerTexto] = useState(d.fila?.detalle ?? "");
  return (
    <Formulario
      titulo={t(d.fila ? "aviso.corregir" : "aviso.nuevo")} ayuda={t("aviso.ayuda")} guardar={t(d.fila ? "guardar" : "agregar")}
      puede={!!titulo.trim() && !!texto.trim()}
      orden={() => d.fila
        ? { tipo: "corregir", id: d.fila.id, titulo, texto, minutos: null, hora: null }
        : { tipo: "agregarAviso", seccion: d.seccion, titulo, texto }}
    >
      <Campo nombre={t("aviso.titulo")} ayuda={t("aviso.titulo_ayuda")} placeholder={t("aviso.titulo_ejemplo")} value={titulo} onChange={(ev) => ponerTitulo(ev.target.value)} autoFocus />
      <CampoLargo nombre={t("aviso.texto")} ayuda={t("aviso.texto_ayuda")} rows={6} className="font-serif text-[17px]" value={texto} onChange={(ev) => ponerTexto(ev.target.value)} />
    </Formulario>
  );
}

/** «9:30» en minutos desde la medianoche. */
const enMinutos = (h: string) => {
  const m = /^(\d{1,2}):(\d{2})$/.exec(h);
  return m && +m[1]! < 24 && +m[2]! < 60 ? +m[1]! * 60 + +m[2]! : null;
};

/** Oración, sermón, ofrenda: con el nombre alcanza. */
function MomentoForm({ d }: { d: Extract<Abierto, { que: "aviso" | "cuenta" | "momento" }> }) {
  const [nombre, ponerNombre] = useState(d.fila?.titulo ?? "");
  const [quien, ponerQuien] = useState(d.fila?.detalle ?? "");
  const [m, ponerM] = useState(String(d.fila?.minutos ?? ""));
  const minutos = Math.min(Math.round(Number(m)), 600) || null;
  return (
    <Formulario
      titulo={t(d.fila ? "momento.corregir" : "momento.nuevo")} ayuda={t("momento.ayuda")} guardar={t(d.fila ? "guardar" : "agregar")} puede={!!nombre.trim()}
      orden={() => d.fila
        ? { tipo: "corregir", id: d.fila.id, titulo: nombre, texto: quien, minutos, hora: null }
        : { tipo: "agregarMomento", seccion: d.seccion, nombre, quien, minutos }}
    >
      <Campo nombre={t("momento.nombre")} placeholder={t("momento.ejemplo")} value={nombre} onChange={(ev) => ponerNombre(ev.target.value)} maxLength={80} autoFocus />
      <div className="grid grid-cols-[1fr_9rem] gap-4">
        <Campo nombre={t("momento.quien")} ayuda={t("momento.opcional")} value={quien} onChange={(ev) => ponerQuien(ev.target.value)} maxLength={80} />
        <Campo type="number" min={1} max={600} nombre={t("momento.minutos")} ayuda={t("momento.opcional")} value={m} onChange={(ev) => ponerM(ev.target.value)} className="font-mono" />
      </div>
    </Formulario>
  );
}

function PlantillasForm() {
  return (
    <Dialogo titulo={t("plantillas")} ayuda={t("plantillas.ayuda")} alCerrar={cerrar}>
      <Cuerpo className="gap-0.5 px-4 pb-5">
        {PLANTILLAS.map((cual, i) => (
          <button key={cual} type="button" autoFocus={!i} className="rounded-lg px-3 py-2 text-left hover:bg-caja2" onClick={() => haz({ tipo: "usarPlantilla", cual })}>
            <span className="block text-blanco">{t(`plantilla.${cual}`)}</span>
            <span className="block text-sm text-tenue">{t(`plantilla.${cual}.ayuda`)}</span>
          </button>
        ))}
      </Cuerpo>
    </Dialogo>
  );
}

function CuentaForm({ d }: { d: Extract<Abierto, { que: "aviso" | "cuenta" | "momento" }> }) {
  const [titulo, ponerTitulo] = useState(d.fila?.titulo ?? t("cuenta.titulo"));
  const [como, elegir] = useState<"minutos" | "hora">(d.fila?.minutos ? "minutos" : "hora");
  const [m, ponerM] = useState(String(d.fila?.minutos ?? 5));
  const [h, ponerH] = useState(hora(d.fila?.hora ?? 9 * 60 + 30).padStart(5, "0"));
  const minutos = como === "minutos" ? Number(m) || null : null;
  const alas = como === "hora" ? enMinutos(h) : null;
  return (
    <Formulario
      titulo={t(d.fila ? "cuenta.corregir" : "cuenta.nueva")} ayuda={t("cuenta.ayuda")} guardar={t(d.fila ? "guardar" : "agregar")}
      puede={(minutos ?? 0) > 0 || alas !== null}
      orden={() => d.fila
        ? { tipo: "corregir", id: d.fila.id, titulo, texto: "", minutos, hora: alas }
        : { tipo: "agregarCuenta", seccion: d.seccion, titulo, minutos, hora: alas }}
    >
      <Campo nombre={t("cuenta.que_dice")} value={titulo} onChange={(ev) => ponerTitulo(ev.target.value)} autoFocus />
      <Elegir nombre={t("cuenta.termina")} valor={como} alElegir={elegir} opciones={[["hora", t("cuenta.a_una_hora")], ["minutos", t("cuenta.en_minutos")]]} />
      {como === "hora"
        ? <Campo type="time" nombre={t("cuenta.hora")} value={h} onChange={(ev) => ponerH(ev.target.value)} className="w-36 font-mono" />
        : <Campo type="number" min={1} max={600} nombre={t("cuenta.cuantos")} ayuda={t("cuenta.cuantos_ayuda")} value={m} onChange={(ev) => ponerM(ev.target.value)} className="w-36 font-mono" />}
    </Formulario>
  );
}

function CitasForm({ seccion }: { seccion: number | null }) {
  const [texto, poner] = useState("");
  return (
    <Formulario titulo={t("citas.titulo")} ayuda={t("citas.ayuda")} guardar={t("agregar")} puede={!!texto.trim()} orden={() => ({ tipo: "pegarCitas", texto, seccion })}>
      <CampoLargo nombre={t("citas.texto")} rows={9} className="font-mono text-[15px]" placeholder={t("citas.ejemplo")} value={texto} onChange={(ev) => poner(ev.target.value)} autoFocus />
    </Formulario>
  );
}

const VERSIONES = [["RVR 95", "RV 1995"], ["RVR 1960", "RV 1960"], ["DHH", "DHH"], ["TLA", "TLA"]] as const;

/** Versículos de una versión con dueño: los que se van a citar. */
function PegadosForm() {
  const hay = usar("pegados");
  const [version, elegir] = useState<(typeof VERSIONES)[number][0]>("RVR 95");
  const [texto, poner] = useState("");
  const aviso = usarDe("estado", (e) => e.aviso?.texto ?? null);
  const mal = usarDe("estado", (e) => !!e.aviso?.problema);
  const cuantos = hay?.length ?? 0;
  useEffect(() => haz({ tipo: "verPegados" }), []);
  // Entraron: el campo queda libre para los que siguen.
  const [mandado, mandar] = useState(false);
  useEffect(() => {
    if (mandado) { poner(""); mandar(false); }
  }, [hay]);
  // Esc se aprieta por costumbre: con algo pegado sin sumar, primero avisa.
  const [avisado, avisar] = useState(false);
  const enviar = () => { mandar(true); haz({ tipo: "pegarVersiculos", version, texto }); };
  return (
    <Dialogo titulo={t("pegados")} ayuda={t("pegados.ayuda", "Reina-Valera 1909")} alCerrar={cerrar} className="w-[680px]" onEscapeKeyDown={(ev) => { if (texto.trim() && !avisado) { ev.preventDefault(); avisar(true); } }}>
      <Cuerpo>
        <Elegir className="w-96" nombre={t("pegados.version")} valor={version} alElegir={elegir} opciones={VERSIONES} />
        <CampoLargo
          nombre={t("pegados.texto")} ayuda={t("pegados.como")} rows={7} className="font-serif text-[17px]" placeholder={t("pegados.ejemplo")} value={texto} autoFocus
          onChange={(ev) => { poner(ev.target.value); avisar(false); mandar(false); }} onKeyDown={(ev) => { if (ev.key === "Enter" && (ev.ctrlKey || ev.metaKey) && texto.trim()) { ev.preventDefault(); enviar(); } }}
        />
        {cuantos > 0 && (
          <section>
            <h3 className="mb-1 text-sm font-semibold text-blanco">{t("pegados.hay", cuantos)}</h3>
            <ul className="max-h-44 overflow-y-auto">
              {hay!.map((p) => (
                <li key={p.lugar.join()} className="group/uno flex items-baseline gap-3 rounded-lg px-2 py-1 hover:bg-caja2">
                  <span className="w-32 shrink-0 text-sm text-blanco">{p.cita}</span>
                  <span className="w-16 shrink-0 text-[13px] text-tenue">{p.version}</span>
                  <span className="flex-1 truncate font-serif text-tinta" title={p.texto}>{p.texto}</span>
                  <Button variant="ghost" size="icon-sm" className="size-6 self-center" aria-label={t("pegados.quitar", p.cita)} onClick={() => { mandar(false); haz({ tipo: "quitarPegado", lugar: p.lugar }); }}><X strokeWidth={1.75} /></Button>
                </li>
              ))}
            </ul>
          </section>
        )}
        <p className="text-sm text-tenue">{t("pegados.limite")}</p>
      </Cuerpo>
      <Botones>
        <p role={avisado || mal ? "alert" : "status"} className={cn("flex-1 text-sm", avisado || mal ? "text-aviso" : "text-tinta")}>{avisado ? t("formulario.se_pierde") : aviso}</p>
        <Button variant="outline" onClick={cerrar}>{t("cerrar")}</Button>
        <Button disabled={!texto.trim()} onClick={enviar}>{t("agregar")}</Button>
      </Botones>
    </Dialogo>
  );
}

function SeccionForm({ seccion }: { seccion: number | null }) {
  const antes = usar("programa")[seccion ?? -1];
  const [nombre, ponerNombre] = useState(antes?.nombre ?? "");
  const [cuando, ponerHora] = useState(antes?.hora ?? "");
  return (
    <Formulario
      titulo={t(antes ? "seccion.cambiar_titulo" : "seccion.nueva")} guardar={t(antes ? "guardar" : "agregar")} puede={!!nombre.trim()} ancho="w-[420px]"
      orden={() => seccion === null ? { tipo: "agregarSeccion", nombre } : { tipo: "nombrarSeccion", seccion, nombre, hora: cuando }}
    >
      <Campo nombre={t("seccion.nombre")} placeholder={t("seccion.ejemplo")} value={nombre} onChange={(ev) => ponerNombre(ev.target.value)} autoFocus />
      {antes && <Campo nombre={t("seccion.hora")} placeholder="9:30" value={cuando} onChange={(ev) => ponerHora(ev.target.value)} className="w-32 font-mono" />}
    </Formulario>
  );
}

function GuardarForm() {
  const [nombre, poner] = useState("");
  const guardados = usar("guardados");
  useEffect(() => haz({ tipo: "verGuardados" }), []);
  // Con «/» o «:» el archivo se llama distinto: eso lo sabe Rust, y lo dice.
  const yaHay = usar("yaHay");
  const igual = (x: string) => x.trim().toLowerCase() === nombre.trim().toLowerCase();
  const ya = yaHay?.[0] === nombre ? yaHay[1] : guardados?.find(([x]) => igual(x))?.[0];
  return (
    <Formulario titulo={t("programa.guardar_titulo")} ayuda={t("programa.guardar_ayuda")} guardar={t(ya ? "programa.reemplazar" : "guardar")} puede={!!nombre.trim()} ancho="w-[440px]" orden={() => ({ tipo: "guardarPrograma", nombre, reemplazar: !!ya })}>
      <Campo nombre={t("programa.nombre")} placeholder={t("programa.nombre_ejemplo")} value={nombre} onChange={(ev) => poner(ev.target.value)} autoFocus />
      {ya && <p role="status" className="text-sm text-aviso">{t("programa.ya_hay_uno", ya)}</p>}
    </Formulario>
  );
}

function AbrirForm() {
  const guardados = usar("guardados");
  const [borrando, borrar] = useState<string | null>(null);
  useEffect(() => haz({ tipo: "verGuardados" }), []);
  return (
    <Dialogo titulo={t("programa.abrir_titulo")} ayuda={t("programa.abrir_ayuda")} alCerrar={cerrar}>
      <Cuerpo className="max-h-[420px] gap-0.5 px-4 pb-5">
        {guardados?.map(([nombre, cuando]) => (
          <div key={nombre} className="group/uno flex h-11 shrink-0 items-center gap-2 rounded-lg pr-1 hover:bg-caja2">
            {borrando === nombre ? (
              <>
                <span className="flex-1 truncate pl-3 text-tinta">{t("programa.borrar_seguro")}</span>
                <Button variant="ghost" size="sm" onClick={() => borrar(null)}>{t("cancelar")}</Button>
                <Button variant="outline" size="sm" onClick={() => { haz({ tipo: "borrarPrograma", nombre }); borrar(null); }}>{t("cancion.borrar")}</Button>
              </>
            ) : (
              <>
                <button type="button" className="flex h-full flex-1 items-center gap-3 rounded-lg px-3 text-left" onClick={() => haz({ tipo: "abrirPrograma", nombre })}>
                  <span className="flex-1 truncate text-blanco">{fecha(nombre)}</span>
                  {fecha(nombre) === nombre && <span className="text-sm text-tenue">{fecha(cuando)}</span>}
                </button>
                <Button variant="ghost" size="icon-sm" className="opacity-0 group-hover/uno:opacity-100 focus-visible:opacity-100" aria-label={t("programa.borrar", fecha(nombre))} onClick={() => borrar(nombre)}><Trash2 strokeWidth={1.75} /></Button>
              </>
            )}
          </div>
        ))}
        {guardados?.length === 0 && <p className="px-2 py-3 text-tenue">{t("programa.sin_guardados")}</p>}
      </Cuerpo>
    </Dialogo>
  );
}

const TECLAS: [string, [string, string][]][] = [
  ["teclas.mostrar", [["Enter", "teclas.mandar"], ["Ctrl Enter", "teclas.ya"], ["↓ ↑", "teclas.flechas"], ["Esc", "teclas.esc"], ["F8", "teclas.negro"], ["Shift F8", "teclas.volver"], ["F6", "teclas.portada"], ["tecla.pausa", "teclas.pausa"], ["F5", "teclas.abrir"]]],
  ["teclas.fila", [["Tab", "teclas.llegar"], ["Alt ↓", "teclas.mover"], ["tecla.supr", "teclas.quitar"]]],
  ["teclas.preparar", [["Shift ↓", "teclas.empezar"], ["Ctrl ↓", "teclas.programa"], ["Ctrl L", "teclas.agregar"], ["Ctrl H", "teclas.antes"], ["Ctrl Z", "teclas.deshacer"], ["Ctrl Y", "teclas.rehacer"], ["F3", "teclas.biblia"], ["F4", "teclas.himnos"], ["F7", "teclas.canciones"]]],
  ["teclas.aspecto", [["Ctrl T", "teclas.fondo"], ["Ctrl + −", "teclas.letra"], ["Ctrl M", "teclas.marcar"], ["Ctrl D", "teclas.doble"], ["Ctrl B", "teclas.cambiar"]]],
];

function Teclas() {
  return (
    <Dialogo titulo={t("teclas")} ayuda={t("teclas.ayuda")} alCerrar={cerrar} className="w-[860px]">
      <Cuerpo className="block columns-2 gap-x-10">
        {TECLAS.map(([grupo, teclas]) => (
          <section key={grupo} className="mb-5 break-inside-avoid">
            <h3 className="mb-1.5 text-sm font-semibold text-blanco">{t(grupo)}</h3>
            {teclas.map(([tecla, que]) => (
              <div key={tecla} className="flex items-baseline gap-3 py-1">
                <span className="w-[92px] shrink-0"><Kbd>{t(tecla)}</Kbd></span><span className="text-tinta">{t(que)}</span>
              </div>
            ))}
          </section>
        ))}
      </Cuerpo>
    </Dialogo>
  );
}

/** Lo que Rust necesita confirmar antes de hacerlo. */
function Pregunta() {
  const que = usarDe("estado", (e) => e.pregunta);
  if (!que) return null;
  const no = () => haz({ tipo: "cancelar" });
  const si = () => haz({ tipo: "confirmar" });
  const extender = () => haz({ tipo: "extender" });
  const [titulo, ayuda, accion, hacer] = {
    terminar: ["pregunta.terminar", "pregunta.terminar.ayuda", "presentar.terminar", si],
    cerrar: ["pregunta.cerrar", "pregunta.cerrar.ayuda", "cerrar", si],
    plantilla: ["pregunta.plantilla", "pregunta.plantilla.ayuda", "plantilla.usar", si],
    duplicadas: ["pregunta.duplicadas", "pregunta.duplicadas.ayuda", "confirmar.extender", extender],
  }[que] as [string, string, string, () => void];
  return (
    <Dialogo titulo={t(titulo)} ayuda={t(ayuda)} alCerrar={no} sinX>
      <Botones className={cn("mt-4", que === "duplicadas" && "justify-between")}>
        {que === "duplicadas" && <Button variant="ghost" className="-ml-3 mr-auto" onClick={si}>{t("confirmar.proyectar_igual")}</Button>}
        <Button variant="outline" onClick={no}>{t(que === "terminar" ? "confirmar.seguir" : "cancelar")}</Button>
        <Button onClick={hacer}>{t(accion)}</Button>
      </Botones>
    </Dialogo>
  );
}

/** El reconocedor de voz se baja una sola vez, y se pregunta antes. */
function PreguntaVoz() {
  const como = usarDe("voz", (v) => v.como);
  if (como !== "pregunta") return null;
  const contestar = (si: boolean) => haz({ tipo: "bajarVoz", si });
  return (
    <Dialogo titulo={t("voz.escuchar_titulo")} ayuda={t("voz.escuchar_ayuda")} alCerrar={() => contestar(false)} sinX>
      <Botones className="mt-4">
        <p className="flex-1 text-sm text-tenue">{t("voz.pregunta")}</p>
        <Button variant="outline" onClick={() => contestar(false)}>{t("cancelar")}</Button>
        <Button onClick={() => contestar(true)}>{t("voz.bajar")}</Button>
      </Botones>
    </Dialogo>
  );
}

function ElAbierto() {
  const d = usarDialogo();
  switch (d?.que) {
    case "cancion": return <CancionForm antes={d.antes} />;
    case "aviso": return <AvisoForm d={d} />;
    case "cuenta": return <CuentaForm d={d} />;
    case "momento": return <MomentoForm d={d} />;
    case "plantillas": return <PlantillasForm />;
    case "citas": return <CitasForm seccion={d.seccion} />;
    case "pegados": return <PegadosForm />;
    case "seccion": return <SeccionForm seccion={d.seccion} />;
    case "guardar": return <GuardarForm />;
    case "abrir": return <AbrirForm />;
    case "semana": return <Semana />;
    case "celular": return <Celular />;
    case "plataforma": return <Plataforma />;
    case "teclas": return <Teclas />;
    default: return null;
  }
}

export const Cuadros = () => (<><ElAbierto /><PreguntaVoz /><Pregunta /></>);
