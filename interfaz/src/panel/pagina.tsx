import { Pencil, Plus, Upload } from "lucide-react";
import { Button } from "@/components/ui/button";
import { CuadroDibujado, reloj, usarFalta } from "@/cuadro";
import { type Cosa, haz, type Pagina as LaPagina, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { Capitulo, Libros } from "./biblia";
import { Resultados } from "./buscador";
import { ELIGE, mandar } from "./clics";
import { abrir } from "./dialogos";
import { Himno, Himnos } from "./himnos";
import { Inicio } from "./inicio";
import { duracion, Monitor, nombre, Proyectar, Titulo } from "./piezas";
import { contadas, Encabezado, FILA, Lista, misma, Renglones } from "./renglones";

const tocarEstrofa = (estrofa: number) => haz({ tipo: "tocarEstrofa", estrofa });

function Letra({ p }: { p: Extract<LaPagina, { tipo: "letra" }> }) {
  const { cosa } = p;
  return (
    <>
      <Encabezado titulo={<Titulo cosa={cosa} />} detalle={p.autor}>
        {cosa.clase === "cancion" && (
          <Button variant="outline" size="sm" onClick={() => abrir({ que: "cancion", antes: { titulo: cosa.titulo, autor: p.autor, letra: p.letra, pie: p.pie } })}>
            <Pencil strokeWidth={1.75} />{t("cancion.editar")}
          </Button>
        )}
      </Encabezado>
      <Renglones clave={cosa.clase + cosa.titulo + cosa.numero} renglones={contadas(p.estrofas)} ancho="w-20" alTocar={tocarEstrofa}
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

function Canciones() {
  const { canciones } = usar("cantos");
  const preparar = (titulo: string) => haz({ tipo: "prepararCancion", titulo, estrofa: 0 });
  return (
    <>
      <Encabezado titulo={t("canciones")} detalle={canciones.length ? t("canciones.las_nuestras", canciones.length) : ""}>
        <Button variant="outline" size="sm" onClick={() => haz({ tipo: "importarCanciones" })}><Upload strokeWidth={1.75} />{t("canciones.importar")}</Button>
        <Button variant="outline" size="sm" onClick={() => abrir({ que: "cancion", antes: null })}><Plus strokeWidth={1.75} />{t("canciones.nueva")}</Button>
      </Encabezado>
      {canciones.length ? (
        <Lista de={canciones}>
          {([titulo, autor]) => (
            <div className={FILA} {...ELIGE} onClick={() => preparar(titulo)}>
              <span className="truncate text-tinta">{titulo}</span>
              <span className="flex-1 truncate text-sm text-tenue">{autor}</span>
              <Proyectar deQue={titulo} alTocar={() => { preparar(titulo); mandar(); }} />
            </div>
          )}
        </Lista>
      ) : (
        <div className="flex-1 px-8 pt-3">
          <p className="text-[17px] text-blanco">{t("canciones.vacia")}</p>
          <p className="mt-1.5 max-w-[60ch] text-tenue">{t("canciones.traer.ayuda")}</p>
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
    case "libros": return <Libros />;
    case "himnos": return <Himnos />;
    case "letra": return p.cosa.clase === "himno" ? <Himno p={p} /> : <Letra p={p} />;
    case "canciones": return <Canciones />;
    default: return <UnaCosa key={nombre(p.cosa)} p={p} />;
  }
}

export function Pagina() {
  const buscando = usarDe("busca", ([, b]) => b.consulta !== "" && !b.exacta);
  return buscando ? <Resultados /> : <Abierta />;
}
