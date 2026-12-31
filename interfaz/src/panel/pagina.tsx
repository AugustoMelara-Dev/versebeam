import { cn } from "cn";
import { ChevronLeft, ChevronRight, Music, Pencil, Plus, Upload } from "lucide-react";
import { memo, type ReactNode, useEffect, useMemo, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { Elegir } from "@/components/ui/campo";
import { CuadroDibujado, reloj, usarFalta } from "@/cuadro";
import { type Cosa, haz, type Pagina as LaPagina, type Punto, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { Resultados } from "./buscador";
import { abrir } from "./dialogos";
import { BotonDibujo, duracion, Monitor, nombre, Titulo } from "./piezas";

const misma = (a: Cosa, b: Cosa) => a.clase === b.clase && (a.numero !== null ? a.numero === b.numero : a.titulo === b.titulo);

function Encabezado({ titulo, detalle, children }: { titulo: ReactNode; detalle?: ReactNode; children?: ReactNode }) {
  return (
    <header className="flex min-h-[70px] shrink-0 items-center gap-3 px-8 pt-4 pb-2">
      <h1 className="truncate font-serif text-[27px] leading-tight text-blanco">{titulo}</h1>
      <span className="flex-1 truncate text-sm text-tenue">{detalle}</span>
      {children}
    </header>
  );
}

/** Un versículo o una estrofa: qué es y si está en vivo o listo. */
const Renglon = memo(function Renglon({ rotulo, texto, como, ancho, i, alTocar }: {
  rotulo: string; texto: string; como: "" | "vivo" | "negro" | "listo"; ancho: string; i: number; alTocar: (i: number, extender: boolean) => void;
}) {
  const marca = como === "vivo" || como === "listo";
  const letra = { vivo: "font-semibold text-vivo-letra", listo: "font-semibold text-listo", negro: "text-tenue", "": "text-tenue" }[como];
  return (
    <div data-i={i} onClick={(ev) => alTocar(i, ev.shiftKey)} className={cn("relative flex gap-4 rounded-lg px-3 py-[7px] hover:bg-caja2", marca && "bg-caja2")}>
      {marca && <i className={cn("absolute inset-y-2 left-0 w-[3px] rounded-full", como === "vivo" ? "bg-vivo" : "bg-listo")} />}
      <span className={cn("shrink-0 pt-[3px] text-[13px] tabular-nums", ancho, letra)}>{rotulo}</span>
      <span className={cn("flex-1 font-serif text-[17.5px] leading-[1.45] whitespace-pre-line min-[1600px]:text-[21px]", marca ? "text-blanco" : "text-tinta")}>{texto}</span>
      {como && <span className={cn("shrink-0 pt-[3px] text-[13px]", letra)}>{t({ vivo: "monitor.en_vivo", listo: "estado.listo", negro: "estado.en_negro" }[como])}</span>}
    </div>
  );
});

/** Los renglones de una página. Se corre sola para mostrar el que importa. */
function Renglones({ clave, renglones, ancho, tramo, alTocar }: {
  clave: string;
  renglones: [string, string][];
  ancho: string;
  /** De qué a qué renglón va ese punto, si es de esta página. */
  tramo: (p: Punto | null) => [number, number] | null;
  alTocar: (i: number, extender: boolean) => void;
}) {
  const e = usar("estado");
  const caja = useRef<HTMLDivElement>(null);
  const vivo = tramo(e.vivo);
  const listo = tramo(e.listo);
  const mira = listo?.[0] ?? vivo?.[0] ?? 0;
  useEffect(() => {
    caja.current?.querySelector(`[data-i="${mira}"]`)?.scrollIntoView({ block: mira > 1 ? "center" : "nearest" });
  }, [clave, mira]);
  const en = (x: [number, number] | null, i: number) => !!x && i >= x[0] && i <= x[1];
  return (
    <div ref={caja} className="flex-1 overflow-y-auto px-5 pb-6">
      {renglones.map(([rotulo, texto], i) =>
        texto ? (
          <Renglon key={i} i={i} rotulo={rotulo} texto={texto} ancho={ancho} alTocar={alTocar}
            como={en(vivo, i) && !e.negro ? "vivo" : en(listo, i) ? "listo" : en(vivo, i) ? "negro" : ""} />
        ) : null,
      )}
    </div>
  );
}

const tocarVersiculo = (i: number, extender: boolean) => haz({ tipo: "clic", versiculo: i + 1, extender });
const tocarEstrofa = (estrofa: number) => haz({ tipo: "tocarEstrofa", estrofa });

function Capitulo({ p }: { p: Extract<LaPagina, { tipo: "capitulo" }> }) {
  const renglones = useMemo(() => p.versiculos.map((v, i): [string, string] => [String(i + 1), v]), [p.versiculos]);
  return (
    <>
      <Encabezado titulo={p.titulo} detalle={p.biblia}>
        <BotonDibujo icono={ChevronLeft} nombre={t("capitulo.anterior")} onClick={() => haz({ tipo: "capitulo", paso: -1 })} />
        <BotonDibujo icono={ChevronRight} nombre={t("capitulo.siguiente")} onClick={() => haz({ tipo: "capitulo", paso: 1 })} />
      </Encabezado>
      {p.falta ? <p className="px-8 text-[17px] text-tenue">{p.falta}</p> : (
        <Renglones clave={p.titulo} renglones={renglones} ancho="w-6 text-right" alTocar={tocarVersiculo}
          tramo={(x) => (x && x.libro === p.libro && x.capitulo === p.capitulo ? [x.desde - 1, x.hasta - 1] : null)} />
      )}
    </>
  );
}

function Letra({ p }: { p: Extract<LaPagina, { tipo: "letra" }> }) {
  const { cosa } = p;
  return (
    <>
      <Encabezado titulo={<Titulo cosa={cosa} />} detalle={p.autor}>
        {p.conMusica && (
          <Button variant="outline" size="sm" onClick={() => haz({ tipo: "musicaDeHimno", numero: cosa.numero! })}>
            <Music strokeWidth={1.75} />{t("mandar.musica")}
          </Button>
        )}
        {cosa.clase === "cancion" && (
          <Button variant="outline" size="sm" onClick={() => abrir({ que: "cancion", antes: { titulo: cosa.titulo, autor: p.autor, letra: p.letra, pie: p.pie } })}>
            <Pencil strokeWidth={1.75} />{t("cancion.editar")}
          </Button>
        )}
      </Encabezado>
      <Renglones clave={cosa.clase + cosa.titulo + cosa.numero} renglones={p.estrofas} ancho="w-20" alTocar={tocarEstrofa}
        tramo={(x) => (x && misma(x.cosa, cosa) ? [x.i, x.i] : null)} />
    </>
  );
}

/** El tiempo que falta, enorme: se lee desde la otra punta de la mesa. */
function Falta({ cosa }: { cosa: Cosa }) {
  const { video: v } = usar("tiempos");
  const negro = usarDe("estado", (e) => e.negro);
  const cuenta = usarFalta(v?.fin ?? null, v?.falta ?? null);
  if (!v) return null;
  const esCuenta = cosa.clase === "cuenta";
  const falta = esCuenta ? cuenta : v.total === null ? null : v.total - v.segundos;
  return (
    <div className="flex flex-1 flex-col justify-center px-[12%]">
      <h1 className="line-clamp-2 font-serif text-[27px] leading-tight text-blanco"><Titulo cosa={cosa} /></h1>
      <p className="mt-3 text-[clamp(110px,13vw,200px)] leading-none font-semibold tracking-tight tabular-nums text-blanco">{falta === null ? "–:––" : reloj(falta)}</p>
      <p className="mt-4 text-[17px] tabular-nums text-tenue">
        {t(v.termino ? "tiempo.termino" : negro && !esCuenta ? "tiempo.en_negro" : !v.corre ? "tiempo.en_pausa" : esCuenta ? "tiempo.para_empezar" : "tiempo.falta")}
        {!esCuenta && v.total !== null && ` · ${t("tiempo.va", reloj(v.segundos), reloj(v.total))}`}
      </p>
    </div>
  );
}

function UnaCosa({ p }: { p: Extract<LaPagina, { tipo: "cosa" }> }) {
  const { cosa } = p;
  const vivo = usarDe("estado", (e) => !!e.vivo && misma(e.vivo.cosa, cosa));
  const listo = usarDe("estado", (e) => !!e.listo && misma(e.listo.cosa, cosa));
  const enTiempo = usarDe("tiempos", (x) => !!x.video);
  const previa = usar("previa");
  const monitor = usar("monitor");
  const fotograma = usar("fotograma");
  if (vivo && enTiempo && !listo) return <Falta cosa={cosa} />;
  const dura = duracion(cosa);
  return (
    <>
      <Encabezado titulo={<Titulo cosa={cosa} />} detalle={t(`clase.${cosa.clase}`)} />
      <div className="flex-1 overflow-y-auto px-8 pb-6">
        {cosa.clase !== "audio" && (listo || vivo) && (
          <Monitor className="max-w-[min(720px,96vh)]"><CuadroDibujado cuadro={listo ? previa : monitor} fotograma={listo ? null : fotograma} /></Monitor>
        )}
        <p className="mt-3 text-tenue">
          {[
            p.falta,
            p.paginas ? t("pdf.cuantas", p.paginas) : "",
            cosa.segundos ? t("tiempo.dura", dura) : "",
            cosa.clase === "video" && t("video.desde_el_principio"),
            cosa.clase === "audio" && t("audio.no_cambia"),
            cosa.clase === "cuenta" && t(cosa.hora === null ? "cuenta.al_mandarla" : "cuenta.hasta_la_hora", dura),
          ].filter(Boolean).join(" ")}
        </p>
      </div>
    </>
  );
}

const EJEMPLOS = [["jn316", "inicio.cita"], ["h331", "inicio.himno"], ["no se turbe", "inicio.palabras"]] as const;

function Inicio() {
  const conHimnos = usarDe("cantos", (c) => c.himnos.length > 0);
  return (
    <div className="flex flex-1 flex-col justify-center overflow-y-auto px-[12%] py-6">
      <h1 className="font-serif text-[34px] leading-tight text-blanco">{t("inicio.titulo")}</h1>
      <p className="mt-2 max-w-[46ch] text-[17px] text-tenue">{t("inicio.ayuda")}</p>
      <div className="mt-7 grid max-w-[460px] gap-1">
        {EJEMPLOS.filter(([x]) => x !== "h331" || conHimnos).map(([texto, que]) => (
          <button
            key={texto} type="button" onClick={() => haz({ tipo: "escribir", texto })}
            className="flex h-11 items-center gap-4 rounded-lg border border-linea bg-caja px-3.5 text-left transition-colors duration-100 hover:border-linea2 hover:bg-caja2 active:bg-caja3"
          >
            <span className="w-28 font-mono text-[15px] text-blanco">{texto}</span><span className="text-tenue">{t(que)}</span>
          </button>
        ))}
      </div>
    </div>
  );
}

const ALTO = 40;
/** Miles de renglones: se dibujan solo los que se ven. */
function Lista<T>({ de, children }: { de: T[]; children: (x: T) => ReactNode }) {
  const caja = useRef<HTMLDivElement>(null);
  const [[desde, hasta], ver] = useState([0, 40]);
  const mirar = () => {
    const c = caja.current;
    // El aviso de tamaño puede llegar cuando la lista ya se fue.
    if (!c) return;
    const primero = Math.max(0, Math.floor(c.scrollTop / ALTO) - 8);
    ver((v) => {
      const ultimo = primero + Math.ceil(c.clientHeight / ALTO) + 16;
      return v[0] === primero && v[1] === ultimo ? v : [primero, ultimo];
    });
  };
  useEffect(() => {
    const o = new ResizeObserver(mirar);
    o.observe(caja.current!);
    return () => o.disconnect();
  }, []);
  return (
    <div ref={caja} onScroll={mirar} className="flex-1 overflow-y-auto px-5 pb-6">
      <div className="relative" style={{ height: de.length * ALTO }}>
        {de.slice(desde, hasta).map((x, i) => (
          <div key={desde + i} className="absolute inset-x-0" style={{ top: (desde + i) * ALTO, height: ALTO }}>{children(x)}</div>
        ))}
      </div>
    </div>
  );
}

const FILA = "flex h-full items-center gap-4 rounded-lg px-3 hover:bg-caja2";

function Canciones() {
  const { canciones, himnos } = usar("cantos");
  const [cual, elegir] = useState<"canciones" | "himnos">(canciones.length || !himnos.length ? "canciones" : "himnos");
  // Lo que se acaba de sumar se tiene que ver.
  const habia = useRef(canciones.length);
  useEffect(() => {
    if (canciones.length > habia.current) elegir("canciones");
    habia.current = canciones.length;
  }, [canciones.length]);
  return (
    <>
      <header className="flex min-h-[70px] shrink-0 items-center gap-3 px-8 pt-4 pb-2">
        {himnos.length ? (
          <Elegir nombre={t("canciones")} valor={cual} alElegir={elegir}
            opciones={[["canciones", t("canciones.las_nuestras", canciones.length)], ["himnos", t("canciones.himnario", himnos.length)]]} />
        ) : <h1 className="font-serif text-[27px] text-blanco">{t("canciones")}</h1>}
        <span className="flex-1" />
        <Button variant="outline" size="sm" onClick={() => haz({ tipo: "importarCanciones" })}><Upload strokeWidth={1.75} />{t("canciones.importar")}</Button>
        <Button variant="outline" size="sm" onClick={() => abrir({ que: "cancion", antes: null })}><Plus strokeWidth={1.75} />{t("canciones.nueva")}</Button>
      </header>
      {cual === "himnos" && himnos.length ? (
        <Lista key="himnos" de={himnos}>
          {([numero, titulo, conLetra, conAudio]) => (
            <div className={FILA} onClick={() => haz({ tipo: "prepararHimno", numero })}>
              <span className="w-10 text-right font-mono text-sm text-tenue">{numero}</span>
              <span className="flex-1 truncate text-tinta">{titulo || t("himno.sin_nombre")}</span>
              <span className="text-sm text-tenue">{conLetra ? conAudio && t("himno.con_musica") : t("himno.solo_musica")}</span>
            </div>
          )}
        </Lista>
      ) : canciones.length ? (
        <Lista key="canciones" de={canciones}>
          {([titulo, autor]) => (
            <div className={FILA} onClick={() => haz({ tipo: "prepararCancion", titulo, estrofa: 0 })}>
              <span className="truncate text-tinta">{titulo}</span>
              <span className="flex-1 truncate text-sm text-tenue">{autor}</span>
            </div>
          )}
        </Lista>
      ) : (
        <div className="flex-1 px-8 pt-3">
          <p className="text-[17px] text-blanco">{t("canciones.vacia")}</p>
          <p className="mt-1.5 max-w-[60ch] text-tenue">{t("canciones.vacia.ayuda")}</p>
        </div>
      )}
    </>
  );
}

function Abierta() {
  const p = usar("pagina");
  switch (p.tipo) {
    case "inicio": return <Inicio />;
    case "capitulo": return <Capitulo p={p} />;
    case "letra": return <Letra p={p} />;
    case "canciones": return <Canciones />;
    default: return <UnaCosa key={nombre(p.cosa)} p={p} />;
  }
}

export function Pagina() {
  const buscando = usarDe("busca", ([, b]) => b.consulta !== "" && !b.exacta);
  return buscando ? <Resultados /> : <Abierta />;
}
