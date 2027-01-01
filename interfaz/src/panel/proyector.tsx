// La derecha del panel: lo que ve la iglesia y lo que está listo.
import { cn } from "cn";
import { ArrowDown, ArrowUp, Eraser, Eye, EyeOff, Pause, Play, UsersRound, Volume2 } from "lucide-react";
import { type PointerEvent, type ReactNode, useRef } from "react";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { Slider } from "@/components/ui/slider";
import { Pista } from "@/components/ui/tooltip";
import { CuadroDibujado, reloj, usarFalta } from "@/cuadro";
import { type Estado, haz, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { alBuscador, BotonDibujo, deQuien, Monitor, nombre, Senal, Titulo } from "./piezas";

/** Por qué no sale nada al proyector, y qué hacer. */
function problema(e: Estado): { titulo: string; ayuda: string; boton?: [string, () => void] } | null {
  if (e.duplicadas && !e.presentando)
    return { titulo: t("pantallas.duplicadas"), ayuda: t("proyector.duplicadas.ayuda"), boton: [t("pantallas.extender"), () => haz({ tipo: "extender" })] };
  if (e.desconectado) return { titulo: t("proyector.se_corto"), ayuda: t("proyector.se_corto.ayuda") };
  if (e.presentando) return null;
  if (!e.hayProyector) return { titulo: t("monitor.sin_proyector"), ayuda: t("proyector.falta.ayuda") };
  return { titulo: t("proyector.cerrado"), ayuda: t("proyector.cerrado.ayuda"), boton: [t("proyector.abrir"), () => haz({ tipo: "presentar" })] };
}

function EnVivo() {
  const e = usar("estado");
  const monitor = usar("monitor");
  const fotograma = usar("fotograma");
  const mal = problema(e);
  const arreglar = mal?.boton && <Button variant="outline" size="sm" className="mt-2 bajo:mt-0" onClick={mal.boton[1]}>{mal.boton[0]}</Button>;
  const alAire = !!e.vivo && !e.negro && e.presentando;
  // Tocar una palabra la marca; arrastrar marca hasta donde se suelta.
  const desde = useRef<[number, number] | null>(null);
  const marcable = alAire && monitor.tipo === "texto" && e.vivo?.cosa.clase === "biblia";
  const donde = (ev: PointerEvent<HTMLDivElement>): [number, number] => {
    const r = ev.currentTarget.getBoundingClientRect();
    return [(ev.clientX - r.left) / r.width, (ev.clientY - r.top) / r.height];
  };
  return (
    <>
      <div className="flex h-6 items-center gap-3">
        {alAire ? <Senal tipo="vivo" /> : <Senal tipo="nada">{t("estado.en_negro")}</Senal>}
        <span className="flex-1 truncate text-tenue">{e.vivo && nombre(e.vivo.cosa)}</span>
        {e.marcado && alAire && (
          <Button variant="ghost" size="sm" className="-mr-2 h-7" onClick={() => haz({ tipo: "quitarMarca" })}><Eraser strokeWidth={1.75} />{t("resaltar.quitar")}</Button>
        )}
      </div>
      <Monitor
        aria-label={t("proyector.lo_que_ve")}
        onPointerDown={(ev) => (desde.current = marcable ? donde(ev) : null)}
        onPointerUp={(ev) => {
          if (desde.current) haz({ tipo: "resaltarEn", desde: desde.current, hasta: donde(ev) });
          desde.current = null;
        }}
        className={cn("mx-auto mt-2.5 w-full max-w-[calc((100vh-464px)*16/9)] bajo:max-w-[calc((100vh-410px)*16/9)] shrink-0", alAire && "border-vivo/60", mal && "border-aviso/60", marcable && "cursor-text")}
      >
        <div className={cn("absolute inset-0", !alAire && "opacity-25")}><CuadroDibujado cuadro={e.vivo ? monitor : null} fotograma={fotograma} /></div>
        {mal && (
          <div role="alert" className="absolute inset-0 flex flex-col items-center justify-center gap-1 bg-negro px-6 text-center bajo:px-2 bajo:leading-tight">
            <p className="font-semibold text-aviso">{mal.titulo}</p>
            <div className="contents bajo:hidden"><p className="text-sm text-tinta">{mal.ayuda}</p>{arreglar}</div>
          </div>
        )}
        {!mal && e.vivo && e.negro && (
          <div className="absolute inset-0 flex items-center justify-center">
            <Button variant="outline" size="sm" className="bg-negro" onClick={() => haz({ tipo: "volver" })}><Eye strokeWidth={1.75} />{t("negro.volver")} <Kbd className="bajo:hidden">Shift F8</Kbd></Button>
          </div>
        )}
      </Monitor>
      {/* En una ventana baja el monitor solo tiene lugar para decir qué pasó. */}
      {mal && <div role="alert" className="mt-1.5 hidden h-9 items-center gap-3 text-sm leading-tight text-tinta bajo:flex"><p className="line-clamp-2 flex-1">{mal.ayuda}</p>{arreglar}</div>}
      <div className={cn("contents", mal && "bajo:hidden")}><Avance e={e} /></div>
      <div className="mt-1.5 mb-2 grid grid-cols-3 gap-2 bajo:mb-1.5">
        <Pista texto={t("anterior")} tecla="↑"><Button variant="outline" disabled={!e.vivo?.antes} onClick={() => haz({ tipo: "paso", paso: -1 })}><ArrowUp />{t("anterior")}</Button></Pista>
        <Pista texto={t("siguiente")} tecla="↓"><Button variant="outline" disabled={!e.vivo?.despues} onClick={() => haz({ tipo: "paso", paso: 1 })}><ArrowDown />{t("siguiente")}</Button></Pista>
        {/* Este botón nunca muestra nada: volver está en otro lado. */}
        <Pista texto={t("negro.apaga")} tecla="F8">
          <Button variant="outline" disabled={!e.vivo} aria-pressed={e.negro} onClick={() => haz({ tipo: "apagar" })}>
            <EyeOff strokeWidth={1.75} />{t("negro")}
          </Button>
        </Pista>
      </div>
    </>
  );
}

/** Por dónde va lo que está en vivo. Siempre ocupa lo mismo: nada se corre. */
function Avance({ e }: { e: Estado }) {
  const { video: v } = usar("tiempos");
  const cuenta = usarFalta(v?.fin ?? null, v?.falta ?? null);
  const caja = "mt-1.5 flex h-9 items-center gap-3 text-sm text-tenue";
  if (!e.vivo) return <div className={caja}>{t("proyector.vacio")}</div>;
  if (!v)
    return (
      <div className={caja}>
        <span className="truncate">{e.negro ? t("negro.como_vuelve") : (e.vivo.lugar !== nombre(e.vivo.cosa) && e.vivo.lugar) || (e.vivo.cuantas > 1 && e.vivo.cosa.clase !== "biblia" ? t("punto.de", e.vivo.i + 1, e.vivo.cuantas) : t(`clase.${e.vivo.cosa.clase}`))}</span>
      </div>
    );
  const esCuenta = e.vivo.cosa.clase === "cuenta";
  const falta = esCuenta ? cuenta : v.total === null ? null : v.total - v.segundos;
  return (
    <div className={caja}>
      <BotonDibujo
        icono={v.corre ? Pause : Play} nombre={t(v.corre ? "tiempo.pausar" : v.termino ? "tiempo.de_nuevo" : "tiempo.seguir")} tecla={t("tecla.pausa")}
        disabled={e.negro} onClick={() => haz({ tipo: "pausa" })} className="-ml-1.5 text-blanco"
      />
      {esCuenta ? <span className="flex-1" /> : (
        <Slider value={v.segundos} max={v.total ?? 0} disabled={!v.total} alMover={(segundos) => haz({ tipo: "ir", segundos })} alSoltar={alBuscador} aria-label={t("tiempo.punto")} className="flex-1" />
      )}
      <span className="shrink-0 text-right tabular-nums text-tinta">{falta !== null && t("tiempo.faltan", reloj(falta))}</span>
      {!esCuenta && (
        <>
          <Volume2 className="ml-1 size-4 shrink-0" strokeWidth={1.75} aria-hidden />
          <Slider value={e.volumen} alMover={(volumen) => haz({ tipo: "volumen", volumen })} alSoltar={alBuscador} aria-label={t("volumen")} className="w-16 shrink-0" />
        </>
      )}
    </div>
  );
}

function Listo() {
  const listo = usar("estado").listo;
  const { sigue, momento } = usar("estado");
  const pasar = t(sigue?.clase === "momento" ? "momento.pasar" : "listo.dejar");
  const porVoz = usarDe("estado", (e) => e.porVoz);
  const previa = usar("previa");
  const conMusica = usarDe("estado", (e) => e.conMusica && !!e.listo?.conMusica);
  const audio = listo?.cosa.clase === "audio" || (listo?.cosa.clase === "himno" && !previa);
  return (
    <div className="mt-auto border-t border-linea pt-4 bajo:pt-2.5">
      <div className="flex h-6 items-center gap-3">
        <Senal tipo={listo ? "listo" : "nada"} />
        {porVoz && listo && <span className="text-sm text-celeste">{t("voz.lo_oyo")}</span>}
        {listo && listo.cosa.turnos !== null && (
          <Button variant="outline" size="sm" className="ml-auto h-7" aria-pressed={listo.cosa.turnos} title={t("turnos.ayuda")} onClick={() => { haz({ tipo: "porTurnos", id: null }); alBuscador(); }}>
            <UsersRound strokeWidth={1.75} />{t("turnos.corto")}
          </Button>
        )}
      </div>
      <div className="mt-2.5 flex h-[clamp(104px,19vh,220px)] gap-4 bajo:mt-1.5 bajo:h-[68px]">
        {listo ? (
          <>
            <Monitor className="w-[min(58%,calc(clamp(104px,19vh,220px)*16/9))] shrink-0 bajo:w-[121px] self-start border-listo/60">
              {previa ? <CuadroDibujado cuadro={previa} /> : <p className="absolute inset-0 flex items-center justify-center px-3 text-center text-sm text-tenue">{audio && t("audio.solo_suena")}</p>}
            </Monitor>
            <div className="min-w-0 flex-1">
              <p className="line-clamp-3 font-semibold text-blanco bajo:line-clamp-2"><Titulo cosa={listo.cosa} /></p>
              <p className="mt-0.5 mb-2 line-clamp-2 text-sm text-tenue bajo:mb-0 bajo:line-clamp-1">{listo.lugar}</p>
              {listo.cuantas > 1 && <span className="flex flex-wrap items-center gap-1.5 text-sm leading-tight text-tenue bajo:hidden"><Kbd>Shift ↓</Kbd> {t("listo.otra")}</span>}
            </div>
          </>
        ) : (
          <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-linea2 px-5 text-center bajo:flex-row bajo:px-3">
            <div className={cn("contents bajo:block bajo:min-w-0 bajo:flex-1", sigue && "bajo:text-left")}>
              {momento && <p className="line-clamp-1 text-blanco"><span className="text-tenue">{t("momento.ahora")}</span> {nombre(momento)}{deQuien(momento) && <span className="text-tenue"> · {deQuien(momento)}</span>}</p>}
              {sigue
                ? <p className={cn("line-clamp-2 text-tenue", momento && "bajo:line-clamp-1")}>{t("sigue")} <span className="text-blanco"><Titulo cosa={sigue} /></span></p>
                : !momento && <p className="text-tenue">{t("listo.que_hacer")}</p>}
            </div>
            {sigue && (
              <Pista texto={pasar} tecla="Ctrl ↓">
                <Button variant="outline" size="sm" aria-label={pasar} onClick={() => haz({ tipo: "delPrograma", paso: 1 })}><span className="bajo:hidden">{pasar}</span> <Kbd>Ctrl ↓</Kbd></Button>
              </Pista>
            )}
          </div>
        )}
      </div>
      <Button size="lg" className="mt-4 w-full bajo:mt-2.5 bajo:h-10" disabled={!listo} onClick={() => haz({ tipo: "mandar" })}>
        {t(audio ? "mandar.musica" : conMusica ? "mandar.con_musica" : "mandar")}
        <Kbd className={listo ? "border-negro/30 bg-transparent text-negro" : "border-linea bg-transparent text-gris"}>Enter</Kbd>
      </Button>
    </div>
  );
}

export function Proyector({ arriba }: { arriba: ReactNode }) {
  return (
    <aside className="flex flex-col overflow-y-auto border-l border-linea bg-caja p-4 bajo:py-3" aria-label={t("proyector")}>
      {arriba}
      <EnVivo />
      <Listo />
    </aside>
  );
}
