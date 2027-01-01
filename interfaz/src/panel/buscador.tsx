import { cn } from "cn";
import { Mic, MicOff, Search } from "lucide-react";
import { memo, useEffect, useLayoutEffect, useRef } from "react";
import { Kbd } from "@/components/ui/kbd";
import { alCambiar, type Busca, escritura, haz, leer, type TipoCosa, type Tocado, usar, usarDe, verCambio } from "@/nucleo";
import { t } from "@/textos";
import { ELIGE } from "./clics";
import { BotonDibujo, Icono, Proyectar, Titulo } from "./piezas";

/** El foco no sale del campo: por estos nombres el lector de pantalla sabe qué
 *  quedó elegido. */
const LISTA = "hallados";
const idDe = (k: number) => `hallado-${k}`;

/** El campo escribe solo, sin esperar a nadie: cada letra sale para Rust y
 *  nada de la página se vuelve a dibujar por ella. */
export function Buscador() {
  const campo = useRef<HTMLInputElement>(null);
  const armando = useRef(false);
  const escrito = usarDe("busca", ([, b]) => b.consulta !== "");
  const elegido = usarDe("busca", ([, b]) => (b.consulta && !b.exacta && b.hallados.length ? b.marcado : null));
  const escuchando = usarDe("voz", (v) => v.como === "escuchando");
  const oido = usarDe("voz", (v) => v.texto);

  // Rust borra lo escrito al mandarlo, o lo corrige. Vale si ya leyó todo.
  useEffect(() => {
    const igualar = () => {
      const [n, b, cambios] = leer("busca");
      const c = campo.current;
      if (!c || n !== escritura() || armando.current) return;
      if (c.value !== b.consulta) c.value = b.consulta;
      verCambio(cambios);
    };
    campo.current?.focus({ preventScroll: true });
    igualar();
    return alCambiar("busca", igualar);
  }, []);
  const escribir = () => haz({ tipo: "escribir", texto: campo.current!.value });

  return (
    <div className="flex flex-1 items-center gap-2">
      <label className="flex h-[42px] flex-1 items-center gap-3 rounded-xl border border-linea2 bg-negro px-3.5 transition-colors duration-100 focus-within:border-celeste">
        <Search className="size-[18px] shrink-0 text-tenue" strokeWidth={1.75} aria-hidden />
        <input
          ref={campo} data-buscador onInput={() => armando.current || escribir()}
          onCompositionStart={() => (armando.current = true)}
          onCompositionEnd={() => { armando.current = false; escribir(); }}
          placeholder={escuchando ? oido || t("voz.escuchando") : t("buscar.ejemplos")}
          role="combobox" aria-autocomplete="list" aria-expanded={elegido !== null} aria-controls={elegido === null ? undefined : LISTA}
          aria-activedescendant={elegido === null ? undefined : idDe(elegido)}
          aria-label={t("buscar.que")} spellCheck={false} autoComplete="off"
          className="h-full flex-1 bg-transparent font-mono text-[15px] text-blanco outline-none select-text placeholder:text-tenue"
        />
        {escrito && <span className="flex items-center gap-2 text-sm text-tenue"><Kbd>Esc</Kbd> {t("buscar.borra")}</span>}
      </label>
      <BotonDibujo
        icono={escuchando ? Mic : MicOff} nombre={t(escuchando ? "voz.apagar" : "voz.escuchar")} size="icon"
        aria-pressed={escuchando} onClick={() => haz({ tipo: "microfono" })}
        className={cn(escuchando && "bg-caja3 text-celeste hover:text-celeste")}
      />
    </div>
  );
}

const GRUPOS: [string, TipoCosa[]][] = [
  ["buscar.himnos", ["himno", "cancion"]],
  ["buscar.programa", ["video", "audio", "imagen", "pdf", "cuenta", "portada", "aviso"]],
  ["buscar.biblia", ["biblia"]],
];

const llano = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

function Marcado({ texto, palabras }: { texto: string; palabras: string[] }) {
  return texto.split(/(\s+)/).map((p, i) =>
    palabras.some((x) => llano(p).includes(x)) ? <b key={i} className="font-semibold text-blanco">{p}</b> : p,
  );
}

/** Ese lugar, en la lista que se está viendo: Rust puede ir ya por otra. */
const tocado = (k: number): Tocado => [leer("busca")[1].lista, k];

const Hallado = memo(function Hallado({ h, k, marcado, palabras }: { h: Busca["hallados"][number]; k: number; marcado: boolean; palabras: string }) {
  const caja = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (marcado) caja.current?.scrollIntoView({ block: "nearest" });
  }, [marcado]);
  return (
    <div
      ref={caja} {...ELIGE} id={idDe(k)} role="option" aria-selected={marcado} onClick={() => haz({ tipo: "elegirHallado", cual: tocado(k) })}
      className={cn("group/uno flex h-11 items-center gap-3 @max-[560px]:h-[54px] rounded-lg border border-transparent px-3 hover:bg-caja2", marcado && "border-celeste bg-caja2")}
    >
      <Icono clase={h.cosa.clase} className={cn(marcado && "text-celeste")} />
      {/* Angosto, el texto va debajo: al lado no quedaría nada para leer. */}
      <span className="flex min-w-0 flex-1 items-baseline gap-3 @max-[560px]:flex-col @max-[560px]:gap-0">
        <span className="max-w-[65%] shrink-0 truncate font-semibold text-blanco @max-[560px]:max-w-full"><Titulo cosa={h.cosa} /></span>
        <span className={cn("max-w-full flex-1 truncate text-tenue", h.cosa.clase === "biblia" && "font-serif")}>
          <Marcado texto={h.texto} palabras={palabras.split(" ").filter((p) => p.length > 1)} />
        </span>
      </span>
      {marcado && <span className="@max-[640px]:hidden flex shrink-0 items-center gap-2 text-sm text-tenue"><Kbd>Enter</Kbd> {t("buscar.lo_deja_listo")}</span>}
      <Proyectar siempre={marcado} alTocar={() => haz({ tipo: "ya", cual: tocado(k) })} />
    </div>
  );
}, (a, b) => a.k === b.k && a.marcado === b.marcado && a.palabras === b.palabras && JSON.stringify(a.h) === JSON.stringify(b.h));

/** Lo encontrado, agrupado. Las flechas eligen y Enter lo deja listo. */
export function Resultados() {
  const [, { consulta, hallados, marcado, problema }] = usar("busca");
  const palabras = llano(consulta).trim().replace(/\s+/g, " ");
  if (!hallados.length)
    return (
      <div className="flex-1 px-8 py-7">
        <p className="text-[17px] text-blanco">{problema ?? t("buscar.sin_nada", consulta)}</p>
        <p className="mt-1.5 text-tenue">{t("buscar.sin_nada.ayuda")}</p>
      </div>
    );
  return (
    <div className="flex-1 overflow-y-auto px-5 py-2" id={LISTA} role="listbox" aria-label={t("buscar.encontrados")}>
      {GRUPOS.map(([titulo, clases]) => {
        const suyos = hallados.map((h, k) => ({ h, k })).filter(({ h }) => clases.includes(h.cosa.clase));
        return suyos.length ? (
          <div key={titulo} className="mb-2">
            <div className="px-3 pt-2 pb-1 text-[13px] text-tenue">{t(titulo)}</div>
            {suyos.map(({ h, k }) => <Hallado key={k} h={h} k={k} marcado={k === marcado} palabras={palabras} />)}
          </div>
        ) : null;
      })}
    </div>
  );
}
