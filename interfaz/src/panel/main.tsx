// El panel del operador: arriba, qué se mira y el buscador; en el medio, lo que
// se lee; a la derecha, lo que ve la iglesia. El programa del culto va a la
// izquierda y solo si se usa: no hace falta para poner un versículo. No decide nada: dibuja lo que manda Rust y le cuenta qué se tocó.
import { cn } from "cn";
import { AArrowDown, AArrowUp, BookOpen, ChevronDown, History, Menu as Rayas, Music, Music2, PanelLeftOpen, Settings, Church, Keyboard, MonitorSpeaker, MonitorUp, Smartphone } from "lucide-react";
import { useEffect } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Eleccion, Menu, Opcion, Raya, Titulo as Rotulo } from "@/components/ui/menu";
import { Pista, Pistas } from "@/components/ui/tooltip";
import { alCambiar, anotarPaso, conectar, haz, leer, midiendo, type Pagina as LaPagina, usar, usarDe, yaSeVe } from "@/nucleo";
import icono from "@/pieza/icono.svg";
import { elegirIdioma, t } from "@/textos";
import { Ajustes } from "./ajustes";
import { Buscador } from "./buscador";
import { escucharClics } from "./clics";
import { abrir } from "./dialogos";
import { Cuadros } from "./formularios";
import { Guia } from "./guia";
import { hayLejos, SenalesLejos } from "./lejos";
import { Musica } from "./musica";
import { Pagina } from "./pagina";
import { BotonDibujo, Titulo } from "./piezas";
import { Programa, usarALaVista } from "./programa";
import { Proyector } from "./proyector";
import { SinGuardar } from "./singuardar";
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
  const color = usarDe("ajustes", (a) => a.color);
  const cuadro = (f: keyof typeof MUESTRA) => (
    <i className={cn("h-4 w-6 shrink-0 rounded-[3px] border border-linea2", MUESTRA[f])} style={f === "propio" ? { background: color ?? "#3f3f46" } : undefined} />
  );
  return (
    <div className="-mt-1 mb-2.5 flex h-8 items-center">
      <span className="mr-1 text-sm text-tenue">{t("letra")}</span>
      <BotonDibujo icono={AArrowDown} nombre={t("letra.menos")} tecla="Ctrl −" onClick={() => haz({ tipo: "letra", paso: -1 })} />
      <BotonDibujo icono={AArrowUp} nombre={t("letra.mas")} tecla="Ctrl +" onClick={() => haz({ tipo: "letra", paso: 1 })} />
      <span className="flex-1" />
      <Menu align="end" boton={
        <Button variant="ghost" size="sm" aria-label={`${t("fondo")}: ${t(`fondo.${fondo}`)}`}><span className="text-tenue">{t("fondo")}</span>{cuadro(fondo)}{t(`fondo.${fondo}`)}<ChevronDown strokeWidth={1.75} /></Button>
      }>
        <Rotulo>{t("fondo.de_lo_proximo")}</Rotulo>
        {(["lamina", "oscuro", "claro", ...(propio ? (["propio"] as const) : [])] as const).map((f) => (
          <Eleccion key={f} si={fondo === f} muestra={cuadro(f)} onSelect={() => haz({ tipo: "elegirFondo", fondo: f })}>{t(`fondo.${f}`)}</Eleccion>
        ))}
      </Menu>
    </div>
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
    <footer className={cn("flex min-h-11 shrink-0 items-center gap-x-5 border-t border-linea px-5 text-sm text-tenue", aviso && suena && "@max-[900px]:flex-wrap @max-[900px]:pb-1.5")}>
      {aviso ? (
        <div role={aviso.problema ? "alert" : "status"} className={cn("flex flex-1 items-center gap-x-3 gap-y-1 py-1.5 @max-[420px]:flex-wrap", suena && "@max-[900px]:basis-full", aviso.problema ? "text-aviso" : "text-tinta")}>
          <span className="leading-[1.3]">{aviso.texto}</span>
          {aviso.deshace && <Button variant="outline" size="sm" className="h-7" onClick={() => haz({ tipo: "deshacer" })}>{t("deshacer")} <Kbd>Ctrl Z</Kbd></Button>}
        </div>
      ) : va !== null ? (
        <span className="flex-1 tabular-nums text-tinta">{t("voz.bajando", va)}</span>
      ) : (
        <>
          <span className={cn("shrink-0", suena && "@max-[480px]:hidden")}><Mostrados /></span>
          <div className="flex h-7 flex-1 flex-wrap items-center gap-x-5 gap-y-2 overflow-hidden *:h-7 *:whitespace-nowrap">
            <span className="hidden items-center gap-2 min-[1500px]:flex"><Kbd>Ctrl ↓</Kbd> {t("pie.lo_que_sigue")}</span>
            {/* La música necesita el lugar más que las teclas. */}
            <span className={cn("flex items-center gap-2", suena && "max-[1500px]:hidden")}><Kbd>Ctrl L</Kbd> {t("pie.al_programa")}</span>
            <span className={cn("flex items-center gap-2", suena && "max-[1500px]:hidden")}><Kbd>{t("pie.dos_clics")}</Kbd> {t("pie.proyecta")}</span>
            <span className={cn("flex items-center gap-2", suena && "max-[1500px]:hidden")}><Kbd>Esc</Kbd> {t("pie.negro")}</span>
          </div>
        </>
      )}
      <Musica />
    </footer>
  );
}

const HOJA: Partial<Record<LaPagina["tipo"], string>> = { capitulo: "biblia", libros: "biblia", himnos: "himnos", canciones: "canciones", inicio: "inicio" };
const HOJAS = [["biblia", BookOpen, "F3"], ["himnos", Music, "F4"], ["canciones", Music2, "F7"]] as const;

/** Qué se mira. Tocarla otra vez en la Biblia abre la lista de los libros. */
function Pestanas() {
  const hoja = usarDe("pagina", (p) => (p.tipo === "letra" ? (p.cosa.clase === "himno" ? "himnos" : "canciones") : (HOJA[p.tipo] ?? "")));
  const enCapitulo = usarDe("pagina", (p) => p.tipo === "capitulo");
  return (
    <nav className="flex items-center gap-1" aria-label={t("hojas")}>
      {HOJAS.map(([que, I, tecla]) => (
        <Pista key={que} texto={t(`hoja.${que}.ayuda`)} tecla={tecla}>
          <Button variant="ghost" size="sm" aria-current={hoja === que ? "page" : undefined}
            onClick={() => haz({ tipo: "ver", que: que === "biblia" ? (hoja === que && !enCapitulo ? "biblia" : "libros") : que })}
            className="h-9 px-3 text-[15px] aria-[current=page]:bg-caja3 aria-[current=page]:font-semibold aria-[current=page]:text-blanco">
            <I strokeWidth={1.75} />{t(`hoja.${que}`)}
          </Button>
        </Pista>
      ))}
    </nav>
  );
}

/** Todo lo de arriba: qué se mira, el buscador y lo que está encendido afuera. */
function Arriba({ programa }: { programa: boolean }) {
  const senales = usarDe("lejos", hayLejos);
  const filas = usarDe("programa", (p) => p.reduce((n, s) => n + s.filas.length, 0));
  return (
    <header className="col-span-full flex items-center gap-3 border-b border-linea bg-caja px-4">
      <button type="button" aria-label={t("inicio")} onClick={() => haz({ tipo: "ver", que: "inicio" })} className="shrink-0 rounded-lg"><img src={icono} alt="" className="size-8" /></button>
      {!programa && (
        <Button variant="outline" size="sm" className="h-9" onClick={() => haz({ tipo: "verPrograma", si: true })}>
          <PanelLeftOpen strokeWidth={1.75} />{t("programa")}{filas > 0 && <span className="text-tenue tabular-nums">{filas}</span>}
        </Button>
      )}
      <Pestanas />
      <Buscador />
      {senales > 0 && <SenalesLejos />}
      <MenuGeneral />
    </header>
  );
}

function Panel() {
  const programa = usarALaVista();
  // Recién con el panel dibujado se puede decir que abrió.
  useEffect(() => {
    anotarPaso("el panel armado");
    requestAnimationFrame(() => {
      anotarPaso("el primer cuadro");
      requestAnimationFrame(yaSeVe);
    });
  }, []);
  return (
    <Pistas>
      <div className={cn("grid h-full grid-rows-[60px_minmax(0,1fr)]", programa ? "grid-cols-[clamp(220px,20vw,272px)_minmax(0,1fr)_clamp(340px,30vw,600px)]" : "grid-cols-[minmax(0,1fr)_clamp(392px,33vw,640px)]")}>
        <Arriba programa={programa} />
        {programa && <Programa />}
        <main className="@container flex flex-col"><Pagina /><SinGuardar /><Pie /></main>
        <Proyector arriba={<Aspecto />} />
      </div>
      <Cuadros />
      <Ajustes />
      <Guia />
    </Pistas>
  );
}

anotarPaso("el código de la página");
conectar(
  ["estado", "busca", "monitor", "previa", "pagina", "tiempos", "programa", "cantos", "libros", "mostrados", "voz", "guardados", "yaHay", "pegados", "guia", "ajustes", "semana", "lejos", "fotograma", "sinGuardar", ...(midiendo ? (["medicion"] as const) : [])],
  () => {
    anotarPaso("los datos en la página");
    const idioma = () => elegirIdioma(leer("ajustes").idioma);
    idioma();
    alCambiar("ajustes", idioma);
    escucharTeclado();
    escucharClics();
    createRoot(document.getElementById("raiz")!).render(<Panel />);
    if (midiendo) void import("./medicion").then((m) => m.medirTodo());
  },
);
