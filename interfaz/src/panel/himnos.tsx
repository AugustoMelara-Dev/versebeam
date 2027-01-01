// Los himnos: los del Himnario Adventista que trae el programa y los de la
// carpeta de la iglesia, en una sola lista y por número.
import { Clapperboard, FolderOpen, Music, Play } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Elegir } from "@/components/ui/campo";
import { haz, type Pagina, usar, usarDe } from "@/nucleo";
import { t } from "@/textos";
import { ELIGE, mandar } from "./clics";
import { Proyectar, Titulo } from "./piezas";
import { contadas, Encabezado, FILA, Lista, misma, Renglones } from "./renglones";

/** Si los himnos salen con su música o la letra sola. Vale para todos. */
function ConMusica() {
  const si = usarDe("estado", (e) => e.conMusica);
  return (
    <Elegir nombre={t("himno.como")} valor={si ? "si" : "no"} className="shrink-0 *:flex-none" alElegir={(v) => haz({ tipo: "conMusica", si: v === "si" })}
      opciones={[["si", <span key="si" className="flex items-center gap-1.5"><Music className="size-4 shrink-0" strokeWidth={1.75} aria-hidden />{t("himno.letra_y_musica")}</span>], ["no", t("himno.solo_letra")]]} />
  );
}

export function Himnos() {
  const { himnos, incluidos } = usar("cantos");
  const h = usar("ajustes").himnario;
  const preparar = (numero: number) => haz({ tipo: "prepararHimno", numero });
  return (
    <>
      <Encabezado titulo={t("himnario.titulo")} detalle={t("himnos.cuantos", himnos.length)}><ConMusica /></Encabezado>
      <Lista de={himnos}>
        {([numero, titulo, conLetra, conAudio, conVideo]) => (
          <div className={FILA} data-himno={numero} {...ELIGE} onClick={() => preparar(numero)}>
            <span className="w-10 shrink-0 text-right font-mono text-sm text-tenue">{numero}</span>
            <span className="flex-1 truncate text-tinta">{titulo || t("himno.sin_nombre")}</span>
            <Proyectar deQue={titulo || String(numero)} alTocar={() => { preparar(numero); mandar(); }} />
            <span className="flex shrink-0 items-center justify-end gap-2 text-sm text-tenue">
              {conLetra ? null : t(conAudio ? "himno.solo_musica" : "himno.solo_video")}
              {conLetra && conAudio && <Music className="size-4" strokeWidth={1.75} aria-label={t("himno.con_musica")} />}
              {conVideo && <Clapperboard className="size-4" strokeWidth={1.75} aria-label={t("himno.con_video")} />}
            </span>
          </div>
        )}
      </Lista>
      <div className="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-2 border-t border-linea px-8 py-3">
        <p className="min-w-[min(320px,100%)] flex-1 text-sm text-tenue">{h ? t("himnos.de_la_carpeta", h.letras, h.audios, h.videos) : t("himnos.faltan", incluidos)}</p>
        <Button variant="outline" size="sm" onClick={() => haz({ tipo: "elegirHimnario" })}><FolderOpen strokeWidth={1.75} />{t(h ? "himnario.otra" : "himnario.elegir")}</Button>
      </div>
    </>
  );
}

const tocarEstrofa = (estrofa: number) => haz({ tipo: "tocarEstrofa", estrofa });

export function Himno({ p }: { p: Extract<Pagina, { tipo: "letra" }> }) {
  const { cosa } = p;
  const numero = cosa.numero!;
  return (
    <>
      <Encabezado titulo={<Titulo cosa={cosa} />}>
        {p.conVideo && (
          <Button variant="outline" size="sm" onClick={() => haz({ tipo: "videoDeHimno", numero })}><Clapperboard strokeWidth={1.75} />{t("himno.video")}</Button>
        )}
        {p.conMusica && (
          <Button variant="outline" size="sm" onClick={() => haz({ tipo: "musicaDeHimno", numero })}><Play strokeWidth={1.75} />{t("mandar.musica")}</Button>
        )}
        {p.conMusica && <ConMusica />}
      </Encabezado>
      <p className="truncate px-8 pb-2 text-sm text-tenue">
        {[p.autor, p.conMusica && t(p.sigue ? "himno.va_sola" : "himno.se_aprende")].filter(Boolean).join(" · ")}
      </p>
      <Renglones clave={`himno${numero}`} renglones={contadas(p.estrofas)} ancho="w-14" alTocar={tocarEstrofa}
        tramo={(x) => (x && misma(x.cosa, cosa) ? [x.i, x.i] : null)} />
    </>
  );
}
