// Lo que se usa lejos del panel: el celular de quien ayuda y la pantalla que
// mira quien está adelante.
import { Check, Copy, MonitorSpeaker, RefreshCw, Smartphone } from "lucide-react";
import { type FormEvent, type ReactNode, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Campo, Elegir, Interruptor } from "@/components/ui/campo";
import { Cuerpo, Dialogo } from "@/components/ui/dialogo";
import { reloj, usarFalta } from "@/cuadro";
import { haz, type Lejos, usar } from "@/nucleo";
import { t } from "@/textos";
import { abrir, cerrar } from "./dialogos";
import { BotonDibujo } from "./piezas";

const usaPlataforma = (l: Lejos) => l.plataforma !== null || l.mensaje !== "" || l.fin !== null;
/** Cuántas señales hacen falta. */
export const hayLejos = (l: Lejos) => Number(l.celular) + Number(usaPlataforma(l));

/** Arriba, solo mientras hay algo encendido afuera del panel. */
export function SenalesLejos() {
  const l = usar("lejos");
  const n = l.red.aparatos;
  return (
    <>
      {l.celular && (
        <BotonDibujo icono={Smartphone} nombre={`${t("celular")}: ${aparatos(n)}`} onClick={() => abrir({ que: "celular" })} className={n ? "text-listo hover:text-listo" : l.red.problema ? "text-aviso hover:text-aviso" : ""} />
      )}
      {usaPlataforma(l) && (
        <BotonDibujo icono={MonitorSpeaker} nombre={t("plataforma")} onClick={() => abrir({ que: "plataforma" })} />
      )}
    </>
  );
}

const aparatos = (n: number) => (n ? t(n === 1 ? "celular.conectado" : "celular.conectados", n) : t("celular.ninguno"));

const Direccion = ({ children }: { children: ReactNode }) => <p className="mt-1.5 font-mono text-[17px] text-blanco select-text">{children}</p>;

function Qr({ qr }: { qr: NonNullable<Lejos["qr"]> }) {
  // Con su margen blanco: sin él muchas cámaras no lo leen.
  return (
    <svg viewBox={`-3 -3 ${qr.lado + 6} ${qr.lado + 6}`} className="size-[184px] shrink-0 rounded-lg bg-white" role="img" aria-label="QR" shapeRendering="crispEdges">
      <path d={qr.camino} fill="#000" />
    </svg>
  );
}

export function Celular() {
  const { celular, red, qr } = usar("lejos");
  return (
    <Dialogo titulo={t("celular")} ayuda={t("celular.ayuda")} alCerrar={cerrar} className="w-[600px]">
      <Cuerpo className="gap-5 pb-6">
        <Interruptor nombre={t("celular.usar")} si={celular} alCambiar={(si) => haz({ tipo: "celular", si })} />
        {celular && red.problema && <p role="alert" className="text-aviso">{red.problema}</p>}
        {celular && !red.problema && !red.direccion && <p className="text-tenue">{t("celular.encendiendo")}</p>}
        {celular && red.direccion && (
          <>
            <div className="flex gap-6">
              {qr && <Qr qr={qr} />}
              <div className="flex flex-1 flex-col gap-5">
                <div>
                  <p className="font-semibold text-blanco">1. {t("celular.paso1")}</p>
                  <p className="mt-1 text-tenue">{t("celular.paso1.o")}</p>
                  <Direccion>{red.direccion}</Direccion>
                </div>
                <div>
                  <p className="font-semibold text-blanco">2. {t("celular.paso2")}</p>
                  <p data-pin className="mt-1 font-mono text-[34px] leading-tight tracking-[0.12em] text-blanco select-text">{red.pin}</p>
                </div>
              </div>
            </div>
            {red.espera && <p role="alert" className="text-aviso">{t("celular.espera")}</p>}
            <p className="text-sm text-tenue">{t("celular.pin_cambia")} {t("celular.cortafuegos")}</p>
            <div className="flex min-h-9 items-center gap-3 border-t border-linea pt-4">
              <span role="status" className={red.aparatos ? "flex-1 font-semibold text-listo" : "flex-1 text-tenue"}>{aparatos(red.aparatos)}</span>
              {red.aparatos > 0 && <Button variant="outline" size="sm" onClick={() => haz({ tipo: "echarCelulares" })}>{t("celular.echar")}</Button>}
            </div>
            {red.otras.length > 0 && (
              <div className="flex flex-wrap items-center gap-2 text-sm text-tenue">
                <span>{t("celular.no_abre")}</span>
                {red.otras.map((ip) => <Button key={ip} variant="ghost" size="sm" className="font-mono" onClick={() => haz({ tipo: "otraDireccion", ip })}><RefreshCw strokeWidth={1.75} />{ip}</Button>)}
              </div>
            )}
          </>
        )}
        <Transmision prendido={celular} red={red} />
      </Cuerpo>
    </Dialogo>
  );
}

/** Dónde lee OBS lo que está en vivo. Anda sin wifi: es en esta computadora. */
function Transmision({ prendido, red }: { prendido: boolean; red: Lejos["red"] }) {
  const [copiada, poner] = useState(false);
  useEffect(() => {
    if (!copiada) return;
    const r = setTimeout(() => poner(false), 2000);
    return () => clearTimeout(r);
  }, [copiada]);
  const url = prendido && red.local && `http://${red.local}/transmision`;
  const fallo = prendido && !red.local && (red.direccion || red.problema);
  return (
    <section data-transmision className="flex flex-col gap-1 border-t border-linea pt-4">
      <h3 className="font-semibold text-blanco">{t("transmision")}</h3>
      <p className="text-sm text-tenue">{t(url ? "transmision.ayuda" : "transmision.apagado")}</p>
      {fallo && <p role="alert" className="text-aviso">{t("transmision.sin_puerto")}</p>}
      {url && (
        <>
          <div className="flex items-center gap-3">
            <p className="flex-1 font-mono text-[15px] text-blanco select-text">{url}</p>
            <Button variant="outline" size="sm" onClick={() => void navigator.clipboard.writeText(url).then(() => poner(true), () => {})}>
              {copiada ? <Check strokeWidth={1.75} /> : <Copy strokeWidth={1.75} />}{t(copiada ? "transmision.copiada" : "transmision.copiar")}
            </Button>
          </div>
          <p className="text-sm text-tenue">{t("transmision.entera")}</p>
        </>
      )}
    </section>
  );
}

const Parte = ({ titulo, ayuda, children }: { titulo: string; ayuda?: string; children: ReactNode }) => (
  <section className="flex flex-col gap-2 border-t border-linea pt-4 first:border-0 first:pt-0">
    <div>
      <h3 className="font-semibold text-blanco">{titulo}</h3>
      {ayuda && <p className="text-sm text-tenue">{ayuda}</p>}
    </div>
    {children}
  </section>
);

function TiempoDeHablar({ fin }: { fin: number | null }) {
  const falta = usarFalta(fin, 0);
  if (fin !== null)
    return (
      <div className="flex h-10 items-center gap-3">
        <span className={falta > 0 ? "flex-1 text-[17px] text-blanco tabular-nums" : "flex-1 text-[17px] text-aviso"}>{falta > 0 ? t("plataforma.queda", reloj(falta)) : t("plataforma.se_termino")}</span>
        <Button variant="outline" size="sm" onClick={() => haz({ tipo: "tiempoDeHablar", minutos: null })}>{t("plataforma.quitar")}</Button>
      </div>
    );
  return (
    <div className="flex flex-wrap gap-2">
      {[5, 10, 20, 30, 40, 45].map((m) => <Button key={m} variant="outline" className="tabular-nums" onClick={() => haz({ tipo: "tiempoDeHablar", minutos: m })}>{t("plataforma.minutos", m)}</Button>)}
    </div>
  );
}

function Mensaje({ actual }: { actual: string }) {
  const [texto, poner] = useState(actual);
  const mostrar = (ev: FormEvent) => {
    ev.preventDefault();
    haz({ tipo: "mensaje", texto });
  };
  return (
    <form onSubmit={mostrar} className="flex items-end gap-2">
      <div className="flex-1"><Campo nombre={<span className="sr-only">{t("plataforma.mensaje")}</span>} placeholder={t("plataforma.mensaje.ejemplo")} maxLength={120} value={texto} onChange={(ev) => poner(ev.target.value)} autoFocus /></div>
      <Button className="h-[38px]" disabled={!texto.trim() || texto.trim() === actual}>{t("plataforma.mostrar")}</Button>
      <Button type="button" variant="outline" className="h-[38px]" disabled={!actual} onClick={() => { haz({ tipo: "mensaje", texto: "" }); poner(""); }}>{t("plataforma.quitar")}</Button>
    </form>
  );
}

export function Plataforma() {
  const l = usar("lejos");
  const nadie = "no";
  return (
    <Dialogo titulo={t("plataforma")} ayuda={t("plataforma.ayuda")} alCerrar={cerrar} className="w-[600px]">
      <Cuerpo className="gap-5 pb-6">
        <Parte titulo={t("plataforma.mensaje")} ayuda={t("plataforma.mensaje.ayuda")}><Mensaje actual={l.mensaje} /></Parte>
        <Parte titulo={t("plataforma.tiempo")} ayuda={t("plataforma.tiempo.ayuda")}><TiempoDeHablar fin={l.fin} /></Parte>
        <Parte titulo={t("plataforma.donde")}>
          {l.libres.length ? (
            <Elegir
              nombre={t("plataforma.donde")} valor={l.plataforma === null ? nadie : String(l.plataforma)} alElegir={(v) => haz({ tipo: "plataforma", id: v === nadie ? null : Number(v) })}
              opciones={[[nadie, t("plataforma.nadie")], ...l.libres.map(([id, n, w, h]) => [String(id), `${t("pantalla.n", n)} · ${w}×${h}`] as const)]}
            />
          ) : (
            <p className="text-tinta">{t("plataforma.sin_pantalla")}</p>
          )}
        </Parte>
        <Parte titulo={t("plataforma.tablet")} ayuda={t(l.red.direccion ? "plataforma.tablet.ayuda" : "plataforma.tablet.apagado")}>
          {l.red.direccion
            ? <div className="flex items-baseline gap-6"><Direccion>{l.red.direccion}/plataforma</Direccion><span className="text-tenue">PIN <span className="ml-1 font-mono text-[17px] text-blanco select-text">{l.red.pin}</span></span></div>
            : <Button variant="outline" className="self-start" onClick={() => haz({ tipo: "celular", si: true })}><Smartphone strokeWidth={1.75} />{t("celular.usar")}</Button>}
        </Parte>
      </Cuerpo>
    </Dialogo>
  );
}

