// La Biblia para elegir con el mouse: la versión, el libro, el capítulo y el
// versículo. Escribir la cita sigue siendo lo más rápido.
import { cn } from "cn";
import { BookOpen, ChevronDown, ChevronLeft, ChevronRight, Columns2, FolderOpen, LayoutGrid } from "lucide-react";
import { useMemo, useState } from "react";
import { Button } from "@/components/ui/button";
import { Eleccion, Menu, Opcion, Raya, Titulo as Rotulo } from "@/components/ui/menu";
import { haz, type Pagina, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { BotonDibujo } from "./piezas";
import { Encabezado, Renglones } from "./renglones";

/** Con qué Biblia se lee, y cuál va al lado. Cambia lo próximo que se mande. */
export function Versiones() {
  const biblias = usar("ajustes").biblias;
  const biblia = usarDe("estado", (e) => e.biblia);
  const segunda = usarDe("estado", (e) => (e.doble ? e.segunda : null));
  const sigla = (n: string) => biblias.find((b) => b.nombre === n)?.corto ?? n;
  const corto = sigla(biblia);
  const otra = segunda ? sigla(segunda) : t("biblia.dos");
  return (
    <>
      <Menu align="end" className="w-[340px]" boton={
        <Button variant="outline" size="sm" aria-label={t("biblia.elegir", corto, biblia)}><BookOpen strokeWidth={1.75} /><span className="max-w-48 truncate">{corto}</span><ChevronDown strokeWidth={1.75} /></Button>
      }>
        <Rotulo>{t("biblia.version")}</Rotulo>
        {biblias.map((b) => (
          <Eleccion key={b.id} si={b.nombre === biblia} className="h-[50px]" aria-label={b.nombre} onSelect={() => haz({ tipo: "usarBiblia", cual: b.id })}>
            <span className="block truncate leading-tight">{b.nombre}</span><span className="block truncate text-[13px] leading-tight text-tenue">{b.detalle}</span>
          </Eleccion>
        ))}
        <Raya />
        <Opcion icono={FolderOpen} onSelect={() => haz({ tipo: "abrirBiblia" })}>{t("biblia.de_archivo")}</Opcion>
      </Menu>
      <Menu align="end" className="w-[340px]" boton={
        <Button variant={segunda ? "outline" : "ghost"} size="sm" aria-pressed={!!segunda} aria-label={`${otra}. ${t("biblia.al_lado")}`}><Columns2 strokeWidth={1.75} /><span className={cn(segunda && "max-w-32 truncate")}>{otra}</span></Button>
      }>
        <Rotulo>{t("biblia.al_lado")}</Rotulo>
        <Eleccion si={!segunda} onSelect={() => segunda && haz({ tipo: "doble" })}>{t("biblia.ninguna")}</Eleccion>
        {biblias.filter((b) => b.nombre !== biblia).map((b) => (
          <Eleccion key={b.id} si={b.nombre === segunda} onSelect={() => haz({ tipo: "usarBiblia", cual: b.id, segunda: true })}>{b.nombre}</Eleccion>
        ))}
      </Menu>
    </>
  );
}

const tocarVersiculo = (i: number, extender: boolean) => haz({ tipo: "clic", versiculo: i + 1, extender });

export function Capitulo({ p }: { p: Extract<Pagina, { tipo: "capitulo" }> }) {
  const renglones = useMemo(() => p.versiculos.map((v, i): [string, string] => [String(i + 1), v]), [p.versiculos]);
  return (
    <>
      <Encabezado
        titulo={
          <button type="button" aria-label={t("libros.otro", p.titulo)} onClick={() => haz({ tipo: "ver", que: "libros" })} className="-mx-2 flex max-w-[calc(100%+1rem)] items-center gap-2 rounded-lg px-2 hover:bg-caja2">
            <span className="truncate">{p.titulo}</span><LayoutGrid className="size-[18px] shrink-0 text-tenue" strokeWidth={1.75} aria-hidden />
          </button>
        }
      >
        <BotonDibujo icono={ChevronLeft} nombre={t("capitulo.anterior")} onClick={() => haz({ tipo: "capitulo", paso: -1 })} />
        <BotonDibujo icono={ChevronRight} nombre={t("capitulo.siguiente")} onClick={() => haz({ tipo: "capitulo", paso: 1 })} />
        <Versiones />
      </Encabezado>
      {p.falta ? <p className="px-8 text-[17px] text-tenue">{p.falta}</p> : (
        <Renglones clave={p.titulo} renglones={renglones} ancho="w-6 text-right" alTocar={tocarVersiculo}
          tramo={(x) => (x && x.libro === p.libro && x.capitulo === p.capitulo ? [x.desde - 1, x.hasta - 1] : null)} />
      )}
    </>
  );
}

const ANTIGUO = 39;
const CASILLA = "h-9 rounded-lg border border-linea bg-caja px-2.5 text-tinta transition-colors duration-100 hover:border-gris hover:bg-caja2 hover:text-blanco disabled:border-transparent disabled:bg-transparent disabled:text-linea2";

/** Todos los libros, y al tocar uno, sus capítulos. */
export function Libros() {
  const libros = usar("libros");
  const [cual, elegir] = useState<number | null>(null);
  const grupo = (desde: number, hasta: number, titulo: string) => (
    <section aria-label={titulo} className="mb-5">
      <h2 className="mb-2 text-sm font-semibold text-tenue">{titulo}</h2>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(122px,1fr))] gap-1.5">
        {libros.slice(desde, hasta).map(([nombre, capitulos], i) => (
          <button key={nombre} type="button" disabled={!capitulos} className={cn(CASILLA, "truncate text-left")}
            onClick={() => (capitulos === 1 ? haz({ tipo: "abrirCapitulo", libro: desde + i, capitulo: 1 }) : elegir(desde + i))}>
            {nombre}
          </button>
        ))}
      </div>
    </section>
  );
  const elegido = cual === null ? null : libros[cual];
  return (
    <>
      <Encabezado titulo={elegido ? elegido[0] : t("libros.titulo")} detalle={elegido ? t("libros.capitulo") : ""}>
        {elegido && <Button variant="outline" size="sm" onClick={() => elegir(null)}><ChevronLeft strokeWidth={1.75} />{t("libros.volver")}</Button>}
        <Versiones />
      </Encabezado>
      <div className="flex-1 overflow-y-auto px-8 pt-1 pb-6">
        {elegido ? (
          <div className="grid grid-cols-[repeat(auto-fill,minmax(56px,1fr))] gap-1.5">
            {Array.from({ length: elegido[1] }, (_, i) => (
              <button key={i} type="button" className={cn(CASILLA, "h-11 text-center tabular-nums")} aria-label={`${elegido[0]} ${i + 1}`} onClick={() => haz({ tipo: "abrirCapitulo", libro: cual!, capitulo: i + 1 })}>{i + 1}</button>
            ))}
          </div>
        ) : (<>{grupo(0, ANTIGUO, t("libros.antiguo"))}{grupo(ANTIGUO, libros.length, t("libros.nuevo"))}</>)}
      </div>
    </>
  );
}
