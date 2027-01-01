// Lo que elige cada iglesia. Se aplica y se guarda al tocarlo; el proyector no
// cambia hasta que se mande otra cosa.
import { cn } from "cn";
import { Church, ClipboardPaste, FolderOpen, Image, Monitor as Pantalla, MonitorCog, Palette, Upload, Download, type LucideIcon, Library, X } from "lucide-react";
import { type ReactNode, useState } from "react";
import { Button } from "@/components/ui/button";
import { Campo, Elegir, Interruptor } from "@/components/ui/campo";
import { Dialogo } from "@/components/ui/dialogo";
import { CuadroDibujado } from "@/cuadro";
import { type Ajustes as LosAjustes, type Cuadro, haz, urlDe, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { abrir } from "./dialogos";
import { Monitor } from "./piezas";
import { ProbarSonido } from "./sonido";

const Parte = ({ titulo, ayuda, children }: { titulo: string; ayuda?: ReactNode; children: ReactNode }) => (
  <section className="border-b border-linea py-5 first:pt-0 last:border-0 last:pb-0">
    <h3 className="font-semibold text-blanco">{titulo}</h3>
    {ayuda && <p className="mt-0.5 text-sm text-tenue">{ayuda}</p>}
    <div className="mt-3 flex flex-col gap-3">{children}</div>
  </section>
);

export function Nombre({ a, autoFocus }: { a: LosAjustes; autoFocus?: boolean }) {
  // Lo escrito manda: Rust puede rechazarlo y seguir con lo de antes.
  const [i, poner] = useState({ nombre: a.nombre, ciudad: a.ciudad });
  const cambiar = (x: Partial<typeof i>) => {
    const n = { ...i, ...x };
    poner(n);
    haz({ tipo: "iglesia", ...n });
  };
  return (
    <>
      <Campo nombre={t("ajustes.nombre")} placeholder={t("ajustes.nombre_ejemplo")} value={i.nombre} onChange={(ev) => cambiar({ nombre: ev.target.value })} error={a.faltaIglesia && !i.nombre ? t("ajustes.falta_nombre") : null} autoFocus={autoFocus} />
      <Campo nombre={t("ajustes.ciudad")} placeholder={t("ajustes.ciudad_ejemplo")} value={i.ciudad} onChange={(ev) => cambiar({ ciudad: ev.target.value })} />
    </>
  );
}

/** Sin nombre ni logo todavía no hay portada. */
export const PortadaVacia = ({ cuadro }: { cuadro: Cuadro | null }) =>
  (!cuadro || cuadro.tipo === "negro") && <p className="absolute inset-0 flex items-center justify-center px-6 text-center text-sm text-tenue">{t("portada.vacia")}</p>;

export function Logo({ a }: { a: LosAjustes }) {
  return (
    <div className="flex items-center gap-3">
      <div className="flex h-16 w-28 items-center justify-center rounded-lg border border-linea2 bg-negro p-2" style={{ background: a.logo?.[1] ?? undefined }}>
        {a.logo ? <img src={urlDe(a.logo[0])} alt={t("ajustes.logo")} className="max-h-full max-w-full" /> : <Church className="size-6 text-gris" strokeWidth={1.5} />}
      </div>
      <Button variant="outline" onClick={() => haz({ tipo: "elegirLogo" })}>{t(a.logo ? "ajustes.cambiar_logo" : "ajustes.elegir_logo")}</Button>
      {a.logo && <Button variant="ghost" onClick={() => haz({ tipo: "quitarLogo" })}>{t("ajustes.quitar")}</Button>}
    </div>
  );
}

function LaIglesia({ a }: { a: LosAjustes }) {
  return (
    <>
      <Parte titulo={t("ajustes.portada")} ayuda={t("ajustes.portada.ayuda")}>
        <div className="grid grid-cols-[1fr_300px] gap-6">
          <div className="flex flex-col gap-3"><Nombre a={a} autoFocus={a.faltaIglesia} /></div>
          <Monitor className="self-start"><CuadroDibujado cuadro={a.portada} /><PortadaVacia cuadro={a.portada} /></Monitor>
        </div>
      </Parte>
      <Parte titulo={t("ajustes.logo")}>
        <Logo a={a} />
        <Interruptor nombre={t("ajustes.logo_esquina")} si={a.esquina} disabled={!a.logo} alCambiar={(si) => haz({ tipo: "esquina", si })} />
      </Parte>
    </>
  );
}

export function FondoPropio({ a }: { a: LosAjustes }) {
  return (
    <div className="flex flex-wrap items-center gap-2">
      {a.colores.map((c) => (
        <button
          key={c} type="button" aria-label={t("fondo.color", c)} aria-pressed={a.color === c} onClick={() => haz({ tipo: "color", hex: c })}
          className="size-9 rounded-lg border border-linea2 outline-offset-2 hover:border-tenue aria-pressed:outline-2 aria-pressed:outline-celeste" style={{ background: c }}
        />
      ))}
      <input
        type="color" aria-label={t("fondo.otro_color")} value={a.color ?? "#1d3b53"} onChange={(ev) => haz({ tipo: "color", hex: ev.target.value })}
        className="h-9 w-12 rounded-lg border border-linea2 bg-negro p-1 hover:border-tenue"
      />
      <Button variant="outline" onClick={() => haz({ tipo: "elegirFoto" })}><Image strokeWidth={1.75} />{t(a.foto ? "fondo.cambiar_imagen" : "fondo.imagen")}</Button>
      {(a.color || a.foto) && <Button variant="ghost" onClick={() => haz({ tipo: "quitarFondo" })}>{t("ajustes.quitar")}</Button>}
    </div>
  );
}

function Aspecto({ a }: { a: LosAjustes }) {
  const letra = (x: { moderna?: boolean; centro?: boolean }) => haz({ tipo: "apariencia", moderna: a.moderna, centro: a.centro, ...x });
  return (
    <>
      <Monitor className="mb-5 max-w-[400px]"><CuadroDibujado cuadro={a.muestra} /></Monitor>
      <Parte titulo={t("ajustes.apariencia")}>
        <div className="flex gap-3">
          <Elegir className="w-60" nombre={t("ajustes.apariencia")} valor={a.moderna ? "m" : "c"} alElegir={(v) => letra({ moderna: v === "m" })} opciones={[["c", t("ajustes.letra_clasica")], ["m", t("ajustes.letra_moderna")]]} />
          <Elegir className="w-60" nombre={t("ajustes.alineacion")} valor={a.centro ? "c" : "i"} alElegir={(v) => letra({ centro: v === "c" })} opciones={[["i", t("ajustes.a_la_izquierda")], ["c", t("ajustes.al_centro")]]} />
        </div>
      </Parte>
      <Parte titulo={t("ajustes.fondo_propio")} ayuda={a.corregido ? t("fondo.corregido") : a.foto ? t("fondo.foto_oscurecida") : t("fondo.propio.donde")}>
        <FondoPropio a={a} />
      </Parte>
    </>
  );
}

/** «3, 7, 12 y 40 más». */
const cuales = (n: number[]) => n.slice(0, 12).join(", ") + (n.length > 12 ? t("y_mas", n.length - 12) : "");

function Libros({ a }: { a: LosAjustes }) {
  const biblia = usarDe("estado", (e) => e.biblia);
  const segunda = usarDe("estado", (e) => e.segunda);
  const doble = usarDe("estado", (e) => e.doble);
  const h = a.himnario;
  return (
    <>
      <Parte titulo={t("himnario")} ayuda={t("himnario.ayuda")}>
        {h && (
          <div className="rounded-lg border border-linea2 px-3.5 py-3">
            <p className="font-semibold text-blanco">{t("himnario.tiene", h.letras, h.audios, h.videos)}</p>
            <p className="truncate font-mono text-[13px] text-tenue" title={h.carpeta}>{h.carpeta}</p>
            {h.sinLetra.length > 0 && <p className="mt-2 text-sm text-tinta">{t("himnario.sin_letra", cuales(h.sinLetra))}</p>}
            {h.sinAudio.length > 0 && h.audios > 0 && <p className="mt-1 text-sm text-tinta">{t("himnario.sin_audio", cuales(h.sinAudio))}</p>}
            {h.rotas.length > 0 && <p className="mt-1 text-sm text-aviso">{t("himnario.rotas", h.rotas.slice(0, 5).join("; "))}</p>}
            {h.cuantosSinUsar > 0 && <p className="mt-1 text-sm text-tinta">{t("himnario.sin_usar", h.cuantosSinUsar, h.sinUsar.join(", ") + (h.cuantosSinUsar > h.sinUsar.length ? "…" : ""))}</p>}
            {h.ppt && <p className="mt-1 text-sm text-aviso">{t("himnario.sin_usar_ppt")}</p>}
            {h.otro && <p className="mt-1 text-sm text-tinta">{t("himnario.otro")}</p>}
          </div>
        )}
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => haz({ tipo: "elegirHimnario" })}><FolderOpen strokeWidth={1.75} />{t(h ? "himnario.otra" : "himnario.elegir")}</Button>
          {h && <Button variant="ghost" onClick={() => haz({ tipo: "leerHimnario" })}>{t("himnario.de_nuevo")}</Button>}
          {h && <Button variant="ghost" onClick={() => haz({ tipo: "quitarHimnario" })}>{t("ajustes.quitar")}</Button>}
        </div>
      </Parte>
      <Parte titulo={t("biblia.version")} ayuda={t("biblia.version.ayuda", a.biblias.length)}>
        <div role="radiogroup" aria-label={t("biblia.version")} className="grid grid-cols-2 gap-2">
          {a.biblias.map((b) => (
            <button key={b.id} type="button" role="radio" aria-checked={b.nombre === biblia} onClick={() => haz({ tipo: "usarBiblia", cual: b.id })}
              className={cn("rounded-lg border px-3.5 py-2.5 text-left hover:border-gris hover:bg-caja2", b.nombre === biblia ? "border-celeste bg-caja2" : "border-linea2")}>
              <span className="block truncate font-semibold text-blanco">{b.nombre}</span><span className="block truncate text-sm text-tenue">{b.detalle}</span>
            </button>
          ))}
        </div>
      </Parte>
      <Parte titulo={t("pegados")} ayuda={t("pegados.ayuda", "Reina-Valera 1909")}>
        <div><Button variant="outline" onClick={() => { haz({ tipo: "verAjustes", si: false }); abrir({ que: "pegados" }); }}><ClipboardPaste strokeWidth={1.75} />{t("pegados.pegar")}</Button></div>
      </Parte>
      <Parte titulo={t("segunda.abrir")} ayuda={t("segunda.ayuda")}>
        {segunda && <Interruptor nombre={t("segunda.con_las_dos", segunda)} si={doble} alCambiar={() => haz({ tipo: "doble" })} />}
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => haz({ tipo: "elegirSegunda" })}><FolderOpen strokeWidth={1.75} />{t(segunda ? "segunda.otra" : "segunda.elegir")}</Button>
          {segunda && <Button variant="ghost" onClick={() => haz({ tipo: "intercambiar" })}>{t("segunda.cambiar")}</Button>}
          {segunda && <Button variant="ghost" onClick={() => haz({ tipo: "quitarSegunda" })}>{t("ajustes.quitar")}</Button>}
        </div>
      </Parte>
    </>
  );
}

function Pantallas({ a }: { a: LosAjustes }) {
  const duplicadas = usarDe("estado", (e) => e.duplicadas);
  return (
    <Parte titulo={t("ajustes.pantallas")} ayuda={duplicadas ? undefined : t(a.pantallas.length > 1 ? "ajustes.pantallas.ayuda" : "ajustes.pantallas.una")}>
      {duplicadas && (
        <div className="flex items-center gap-4 rounded-lg border border-aviso/60 px-3.5 py-3">
          <p className="flex-1 text-tinta">{t("confirmar.duplicadas")}</p>
          <Button variant="outline" onClick={() => haz({ tipo: "extender" })}>{t("confirmar.extender")}</Button>
        </div>
      )}
      <div className="flex flex-wrap gap-3">
        {a.pantallas.map((p, i) => (
          <button
            key={p.id} type="button" aria-pressed={p.proyector} disabled={p.panel && !p.proyector} onClick={() => haz({ tipo: "elegirPantalla", id: p.id })}
            className="flex w-52 flex-col items-start gap-1 rounded-lg border border-linea2 p-3.5 text-left not-disabled:hover:border-gris not-disabled:hover:bg-caja2 disabled:border-linea aria-pressed:border-celeste"
          >
            <Pantalla className={cn("size-6", p.proyector ? "text-celeste" : "text-tenue")} strokeWidth={1.5} />
            <span className="mt-1 font-semibold text-blanco">{t("pantalla.n", i + 1)}</span>
            <span className="text-sm text-tenue">{p.ancho} × {p.alto}</span>
            <span className="text-sm text-tinta">{p.proyector ? t("pantalla.iglesia") : p.panel ? t("pantalla.panel") : " "}</span>
          </button>
        ))}
      </div>
    </Parte>
  );
}

const PantallasYSonido = ({ a }: { a: LosAjustes }) => (
  <>
    <Pantallas a={a} />
    <Parte titulo={t("sonido")} ayuda={t("sonido.ayuda")}><ProbarSonido /></Parte>
  </>
);

function Programa({ a }: { a: LosAjustes }) {
  return (
    <>
      <Parte titulo={t("ajustes.otra_computadora")} ayuda={t("ajustes.otra_computadora.ayuda")}>
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => haz({ tipo: "exportar" })}><Upload strokeWidth={1.75} />{t("ajustes.exportar")}</Button>
          <Button variant="outline" onClick={() => haz({ tipo: "importar" })}><Download strokeWidth={1.75} />{t("ajustes.importar")}</Button>
        </div>
      </Parte>
      <Parte titulo={t("ajustes.version", a.version)}>
        <Interruptor nombre={t("ajustes.novedades")} si={a.novedades} alCambiar={(si) => haz({ tipo: "novedades", si })} />
      </Parte>
      <Parte titulo={t("ajustes.la_guia")} ayuda={t("ajustes.la_guia.ayuda")}>
        <div><Button variant="outline" onClick={() => { haz({ tipo: "verAjustes", si: false }); haz({ tipo: "abrirGuia" }); }}>{t("ajustes.guia")}</Button></div>
      </Parte>
    </>
  );
}

const HOJAS: [string, LucideIcon, (p: { a: LosAjustes }) => ReactNode][] = [
  ["ajustes.hoja.iglesia", Church, LaIglesia],
  ["ajustes.hoja.aspecto", Palette, Aspecto],
  ["ajustes.hoja.libros", Library, Libros],
  ["ajustes.hoja.pantallas", Pantalla, PantallasYSonido],
  ["ajustes.hoja.programa", MonitorCog, Programa],
];

export function Ajustes() {
  const a = usar("ajustes");
  return a.abiertos ? <Abiertos a={a} /> : null;
}

function Abiertos({ a }: { a: LosAjustes }) {
  const [hoja, ir] = useState(0);
  const aviso = usarDe("estado", (e) => e.aviso?.texto ?? null);
  const mal = usarDe("estado", (e) => !!e.aviso?.problema);
  const Hoja = HOJAS[hoja]![2];
  return (
    <Dialogo titulo={t("ajustes")} alCerrar={() => haz({ tipo: "verAjustes", si: false })} className="h-[640px] w-[960px]">
      <div className="mt-3 flex min-h-0 flex-1 border-t border-linea">
        <nav className="flex w-52 shrink-0 flex-col gap-0.5 border-r border-linea p-3">
          {HOJAS.map(([nombre, I], i) => (
            <button
              key={nombre} type="button" aria-current={i === hoja ? "page" : undefined} onClick={() => ir(i)}
              className="flex min-h-9 items-center gap-3 rounded-lg px-3 py-1.5 text-left leading-tight text-tenue hover:bg-caja2 hover:text-blanco aria-[current=page]:bg-caja3 aria-[current=page]:font-semibold aria-[current=page]:text-blanco"
            >
              <I className="size-4 shrink-0" strokeWidth={1.75} />{t(nombre)}
            </button>
          ))}
        </nav>
        <div key={hoja} className="flex-1 overflow-y-auto px-6 py-5"><Hoja a={a} /></div>
      </div>
      <footer className="flex min-h-12 shrink-0 items-center gap-3 border-t border-linea px-6 py-2 text-sm" role="status">
        <span className={cn("flex-1 leading-[1.3]", mal ? "text-aviso" : "text-tenue")}>{aviso ?? t("ajustes.se_guarda_solo")}</span>
        {mal && <X className="size-4 text-aviso" aria-hidden />}
      </footer>
    </Dialogo>
  );
}
