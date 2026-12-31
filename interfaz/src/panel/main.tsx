// El panel del operador. Tres zonas fijas: el programa, lo que se lee y lo que
// ve la iglesia. No decide nada: dibuja lo que manda Rust y le cuenta qué se tocó.
import { cn } from "cn";
import { AArrowDown, AArrowUp, ChevronDown, History, Library, Menu as Rayas, Music2, Settings, Church, Keyboard, MonitorSpeaker, MonitorUp, Smartphone } from "lucide-react";
import { useEffect } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Eleccion, Menu, Opcion, Raya, Titulo as Rotulo } from "@/components/ui/menu";
import { Pistas } from "@/components/ui/tooltip";
import { alCambiar, conectar, haz, leer, medir, midiendo, SENCILLA, usar, usarDe } from "@/nucleo";
import icono from "@/pieza/icono.svg";
import { elegirIdioma, t } from "@/textos";
import { Ajustes } from "./ajustes";
import { Buscador } from "./buscador";
import { abrir } from "./dialogos";
import { Cuadros } from "./formularios";
import { Guia } from "./guia";
import { hayLejos, SenalesLejos } from "./lejos";
import { Musica } from "./musica";
import { Pagina } from "./pagina";
import { BotonDibujo, hoy, Titulo } from "./piezas";
import { Programa } from "./programa";
import { Proyector } from "./proyector";
import { escucharTeclado } from "./teclado";

function MenuGeneral() {
  const presentando = usarDe("estado", (e) => e.presentando);
  return (
    <Menu align="end" boton={<Button variant="ghost" size="icon-sm" aria-label={t("menu")}><Rayas strokeWidth={1.75} /></Button>}>
      <Opcion icono={Music2} tecla="F7" onSelect={() => haz({ tipo: "verCanciones" })}>{t("canciones")}</Opcion>
      <Opcion icono={Church} tecla="F6" onSelect={() => haz({ tipo: "prepararPortada" })}>{t("portada.preparar")}</Opcion>
      <Opcion icono={MonitorUp} tecla="F5" onSelect={() => haz({ tipo: "presentar" })}>{t(presentando ? "proyector.cerrar" : "proyector.abrir")}</Opcion>
      <Raya />
      <Opcion icono={Smartphone} onSelect={() => abrir({ que: "celular" })}>{t("celular")}</Opcion>
      <Opcion icono={MonitorSpeaker} onSelect={() => abrir({ que: "plataforma" })}>{t("plataforma")}</Opcion>
      <Raya />
      <Opcion icono={Settings} onSelect={() => haz({ tipo: "verAjustes", si: true })}>{t("ajustes")}</Opcion>
      <Opcion icono={Keyboard} tecla="F1" onSelect={() => abrir({ que: "teclas" })}>{t("teclas")}</Opcion>
    </Menu>
  );
}

const MUESTRA = { lamina: "bg-[linear-gradient(90deg,#05090d_55%,#8a8a86_55%)]", oscuro: "bg-[#05090d]", claro: "bg-white", propio: "" };

/** Cómo sale lo próximo que se mande. Lo que está en vivo no cambia. */
function Aspecto() {
  const fondo = usarDe("estado", (e) => e.fondo);
  const propio = usarDe("estado", (e) => e.tienePropio);
  const biblia = usarDe("estado", (e) => e.biblia);
  const segunda = usarDe("estado", (e) => e.segunda);
  const doble = usarDe("estado", (e) => e.doble);
  const color = usarDe("ajustes", (a) => a.color);
  const cuadro = (f: keyof typeof MUESTRA) => (
    <i className={cn("h-4 w-6 shrink-0 rounded-[3px] border border-linea2", MUESTRA[f])} style={f === "propio" ? { background: color ?? "#3f3f46" } : undefined} />
  );
  return (
    <>
      <BotonDibujo icono={AArrowDown} nombre={t("letra.menos")} tecla="Ctrl −" onClick={() => haz({ tipo: "letra", paso: -1 })} />
      <BotonDibujo icono={AArrowUp} nombre={t("letra.mas")} tecla="Ctrl +" onClick={() => haz({ tipo: "letra", paso: 1 })} />
      <span className="flex-1" />
      <Menu align="end" boton={
        <Button variant="ghost" size="sm" aria-label={`${t("fondo")}: ${t(`fondo.${fondo}`)}`}>{cuadro(fondo)}{t(`fondo.${fondo}`)}<ChevronDown strokeWidth={1.75} /></Button>
      }>
        <Rotulo>{t("fondo.de_lo_proximo")}</Rotulo>
        {(["lamina", "oscuro", "claro", ...(propio ? (["propio"] as const) : [])] as const).map((f) => (
          <Eleccion key={f} si={fondo === f} muestra={cuadro(f)} onSelect={() => haz({ tipo: "elegirFondo", fondo: f })}>{t(`fondo.${f}`)}</Eleccion>
        ))}
        <Raya />
        <Rotulo>{t("biblia.version")}</Rotulo>
        <Eleccion si onSelect={() => {}}>{biblia}</Eleccion>
        {segunda && <Eleccion si={false} onSelect={() => haz({ tipo: "intercambiar" })}>{segunda}</Eleccion>}
        {biblia !== SENCILLA && segunda !== SENCILLA && <Eleccion si={false} onSelect={() => haz({ tipo: "usarSencilla" })}>{SENCILLA}</Eleccion>}
        {segunda && (
          <>
            <Eleccion si={doble} muestra={<Library className="size-4" strokeWidth={1.75} />} onSelect={() => haz({ tipo: "doble" })}>{t("segunda.con_las_dos", segunda)}</Eleccion>
          </>
        )}
      </Menu>
    </>
  );
}

/** Los últimos que salieron, para volver a uno. */
function Mostrados() {
  const mostrados = usar("mostrados");
  if (!mostrados.length) return null;
  return (
    <Menu align="start" side="top" boton={<Button variant="ghost" size="sm" className="-ml-2.5"><History strokeWidth={1.75} />{t("lista.mostrados")}</Button>}>
      {mostrados.slice(0, 12).map((c, i) => (
        <Opcion key={i} tecla={i === 0 ? "Ctrl H" : undefined} onSelect={() => haz({ tipo: "prepararMostrado", cual: i })}><Titulo cosa={c} /></Opcion>
      ))}
    </Menu>
  );
}

function Pie() {
  const aviso = usar("estado").aviso;
  const va = usarDe("voz", (v) => (v.como === "bajando" ? v.va : null));
  const suena = usarDe("tiempos", (x) => !!x.musica);
  return (
    <footer className="flex h-11 shrink-0 items-center gap-5 border-t border-linea px-5 text-sm text-tenue">
      {aviso ? (
        <div role={aviso.problema ? "alert" : "status"} className={cn("flex flex-1 items-center gap-3", aviso.problema ? "text-aviso" : "text-tinta")}>
          <span className="line-clamp-2 leading-[1.25]">{aviso.texto}</span>
          {aviso.deshace && <Button variant="outline" size="sm" className="h-7" onClick={() => haz({ tipo: "deshacer" })}>{t("deshacer")} <Kbd>Ctrl Z</Kbd></Button>}
        </div>
      ) : va !== null ? (
        <span className="flex-1 tabular-nums text-tinta">{t("voz.bajando", va)}</span>
      ) : (
        <>
          <Mostrados />
          <span className="hidden items-center gap-2 min-[1500px]:flex"><Kbd>Ctrl ↓</Kbd> {t("pie.lo_que_sigue")}</span>
          {/* La música necesita el lugar más que las teclas. */}
          <span className={cn("flex items-center gap-2", suena && "max-[1500px]:hidden")}><Kbd>Ctrl L</Kbd> {t("pie.al_programa")}</span>
          <span className={cn("flex items-center gap-2", suena && "max-[1500px]:hidden")}><Kbd>Esc</Kbd> {t("pie.negro")}</span>
          <span className="flex-1" />
        </>
      )}
      <Musica />
    </footer>
  );
}

/** El día, y al lado lo que está encendido afuera del panel. */
function Encabezado() {
  const senales = usarDe("lejos", hayLejos);
  return (
    <div className="flex items-center gap-1 border-r border-b border-linea bg-caja pr-3 pl-4">
      <img src={icono} alt="Versebeam" className="mr-2 size-7" />
      <span className="flex-1 truncate font-semibold text-blanco">{hoy(senales > 0)}</span>
      {senales > 0 && <SenalesLejos />}
      <MenuGeneral />
    </div>
  );
}

function Panel() {
  // Recién con el panel dibujado se puede decir que abrió.
  useEffect(() => {
    requestAnimationFrame(() => requestAnimationFrame(() => medir({ tipo: "pintado", cuadro: 0 })));
  }, []);
  return (
    <Pistas>
      <div className="grid h-full grid-cols-[272px_minmax(0,1fr)_clamp(392px,31vw,600px)] grid-rows-[60px_minmax(0,1fr)]">
        <Encabezado />
        <div className="flex items-center border-b border-linea px-5"><Buscador /></div>
        <div className="flex items-center border-b border-l border-linea bg-caja px-3"><Aspecto /></div>
        <Programa />
        <main className="flex flex-col"><Pagina /><Pie /></main>
        <Proyector />
      </div>
      <Cuadros />
      <Ajustes />
      <Guia />
    </Pistas>
  );
}

conectar(
  ["estado", "busca", "monitor", "previa", "pagina", "tiempos", "programa", "cantos", "mostrados", "voz", "guardados", "pegados", "sol", "guia", "ajustes", "semana", "lejos", "fotograma", ...(midiendo ? (["medicion"] as const) : [])],
  () => {
    const idioma = () => elegirIdioma(leer("ajustes").idioma);
    idioma();
    alCambiar("ajustes", idioma);
    escucharTeclado();
    createRoot(document.getElementById("raiz")!).render(<Panel />);
    if (midiendo) void import("./medicion").then((m) => m.medirTodo());
  },
);
