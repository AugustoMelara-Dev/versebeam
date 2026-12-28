import { type CSSProperties, useEffect, useLayoutEffect, useRef, useState } from "react";
import { ahora, type Cuadro, type Fondo, type Medio, medir, type Renglon, urlDe } from "./nucleo";
import { dibujarPagina } from "./pdf";
import { deAfuera } from "./transporte";

const LAMINAS = import.meta.glob<string>("../../laminas/img/*.jpg", { eager: true, import: "default", query: "?url" });
export const laminaDe = (id: string) => LAMINAS[`../../laminas/img/${id}.jpg`];

/** El color, el grabado o la foto de atrás. */
export function FondoDibujado({ fondo }: { fondo: Fondo }) {
  const lamina = fondo.lamina && laminaDe(fondo.lamina);
  return (
    <div className="absolute inset-0 overflow-hidden" style={{ background: fondo.color }}>
      {fondo.imagen && <img src={urlDe(fondo.imagen)} alt="" className="absolute inset-0 size-full object-cover" />}
      {lamina && <img src={lamina} alt="" className="absolute inset-y-0 right-0 h-full max-w-none" />}
    </div>
  );
}

const lugar = (r: Renglon): CSSProperties => ({
  left: `${r.x * 100}cqw`, top: `${r.y * 100}cqw`, fontSize: `${r.tam * 100}cqw`,
  lineHeight: `${r.alto * 100}cqw`, fontFamily: `"${r.familia}"`, fontWeight: r.peso,
});

/** Los renglones van donde los midió el núcleo: la página no corta ni
 *  acomoda texto. */
export function TextoDibujado({ cuadro }: { cuadro: Extract<Cuadro, { tipo: "texto" }> }) {
  const { logo, fondo } = cuadro;
  const m = 0.14;
  return (
    <div className="absolute inset-0 overflow-hidden [container-type:inline-size]" style={{ color: fondo.letra }}>
      {logo && (
        <div
          className="absolute"
          style={{
            left: `${(logo.x - (logo.placa ? logo.alto * m : 0)) * 100}cqw`,
            top: `${(logo.y - (logo.placa ? logo.alto * m : 0)) * 100}cqw`,
            padding: logo.placa ? `${logo.alto * m * 100}cqw` : 0,
            borderRadius: `${logo.alto * 12}cqw`,
            background: logo.placa ?? undefined,
          }}
        >
          <img src={urlDe(logo.id)} alt="" className="block max-w-none" style={{ width: `${logo.ancho * 100}cqw`, height: `${logo.alto * 100}cqw` }} />
        </div>
      )}
      {cuadro.renglones.map((r, i) =>
        r.marca === null ? (
          <span key={i} className="absolute whitespace-pre" style={lugar(r)}>{r.texto}</span>
        ) : (
          <span
            key={i} className="absolute whitespace-pre"
            style={{ ...lugar(r), color: "#15181a", background: fondo.claro ? "#ffc107" : "#f5d77a", boxShadow: `0 0 0 ${r.tam * 6}cqw ${fondo.claro ? "#ffc107" : "#f5d77a"}`, clipPath: `inset(0 ${-r.tam * 8}cqw)` }}
          >
            {r.texto}
          </span>
        ),
      )}
    </div>
  );
}

export function reloj(segundos: number) {
  const s = Math.max(0, Math.ceil(segundos - 0.05));
  const dos = (n: number) => String(n).padStart(2, "0");
  const h = Math.floor(s / 3600);
  return h ? `${h}:${dos(Math.floor(s / 60) % 60)}:${dos(s % 60)}` : `${Math.floor(s / 60)}:${dos(s % 60)}`;
}

/** Cuántos segundos faltan; se redibuja cuando cambia el número. */
export function usarFalta(fin: number | null, falta: number | null) {
  const cuanto = () => (fin === null ? (falta ?? 0) : Math.max(0, (fin - ahora()) / 1000));
  const [, latir] = useState(0);
  useEffect(() => {
    if (fin === null) return;
    let reloj = 0;
    const seguir = () => {
      latir((n) => n + 1);
      const queda = fin - ahora();
      // Justo cuando cambia el segundo, no cada tanto.
      if (queda > 0) reloj = window.setTimeout(seguir, (queda % 1000) + 5);
    };
    seguir();
    return () => clearTimeout(reloj);
  }, [fin]);
  return cuanto();
}

export function CuentaDibujada({ cuadro }: { cuadro: Extract<Cuadro, { tipo: "cuenta" }> }) {
  const falta = usarFalta(cuadro.fin, cuadro.falta);
  return (
    <div className="absolute inset-0 flex flex-col items-center justify-center overflow-hidden [container-type:inline-size]" style={{ color: cuadro.fondo.letra }}>
      <span className="max-w-[86cqw] truncate text-[3.2cqw] leading-tight">{cuadro.titulo}</span>
      <span className="text-[17cqw] leading-[1.1] font-semibold tabular-nums">{reloj(falta)}</span>
    </div>
  );
}

/** Una página de un PDF. La anterior queda hasta que la nueva está dibujada. */
export function PaginaPdf({ id, pagina, grande, alFallar }: { id: string; pagina: number; grande?: boolean; alFallar?: () => void }) {
  const caja = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let sigue = true;
    const c = caja.current!;
    const escala = devicePixelRatio;
    const [w, h] = grande ? [innerWidth * escala, innerHeight * escala] : [c.clientWidth * 2, c.clientHeight * 2];
    dibujarPagina(id, pagina, w || 640, h || 360).then(
      (canvas) => {
        if (!sigue) return;
        canvas.className = "absolute inset-0 size-full object-contain";
        c.replaceChildren(canvas);
      },
      (e) => {
        console.error(e);
        if (sigue) alFallar?.();
      },
    );
    return () => void (sigue = false);
  }, [id, pagina, grande]);
  return <div ref={caja} className="absolute inset-0 bg-black" />;
}

/** Un cuadro quieto: el monitor del panel y las muestras. El video se ve por
 *  las fotos que manda la proyección. */
export function CuadroDibujado({ cuadro, fotograma }: { cuadro: Cuadro | null; fotograma?: string | null }) {
  if (!cuadro || cuadro.tipo === "negro") return <div className="absolute inset-0 bg-black" />;
  if (cuadro.tipo === "medio") return <MedioQuieto m={cuadro} fotograma={fotograma} />;
  return (
    <>
      <FondoDibujado fondo={cuadro.fondo} />
      {cuadro.tipo === "texto" ? <TextoDibujado cuadro={cuadro} /> : <CuentaDibujada cuadro={cuadro} />}
    </>
  );
}

function MedioQuieto({ m, fotograma }: { m: Medio; fotograma?: string | null }) {
  if (m.clase === "imagen") return <img src={urlDe(m.id)} alt="" className="absolute inset-0 size-full bg-black object-contain" />;
  if (m.clase === "pdf") return <PaginaPdf id={m.id} pagina={m.pagina} />;
  if (fotograma) return <img src={fotograma} alt="" className="absolute inset-0 size-full bg-black object-contain" />;
  return deAfuera ? <div className="absolute inset-0 bg-black" /> : <PrimerCuadro id={m.id} />;
}

/** El comienzo de un video que todavía no salió. De paso, cuenta cuánto dura. */
function PrimerCuadro({ id }: { id: string }) {
  const v = useRef<HTMLVideoElement>(null);
  // Sin esto, el archivo sigue abierto después de sacarlo.
  useLayoutEffect(() => {
    const e = v.current!;
    return () => { e.removeAttribute("src"); e.load(); };
  }, []);
  return (
    <video
      ref={v} key={id} src={urlDe(id)} muted preload="auto" className="absolute inset-0 size-full bg-black object-contain"
      onLoadedMetadata={(ev) => {
        const e = ev.currentTarget;
        if (Number.isFinite(e.duration)) medir({ tipo: "duracion", id, segundos: e.duration });
        // El primer segundo suele ser negro.
        e.currentTime = Math.min(2, e.duration / 4);
      }}
      onError={() => medir({ tipo: "roto", id })}
    />
  );
}
