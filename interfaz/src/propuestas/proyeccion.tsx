import type { ReactNode } from "react";
import { cn } from "cn";
import { type Estado, nombrePunto, type Punto, partes, reloj, textoDe } from "./culto";

const laminas = import.meta.glob<string>("./img/*.jpg", { eager: true, import: "default", query: "?url" });

/** Un paisaje dibujado que hace de video: no hay videos ajenos en el repo. */
function Paisaje({ t, titulo }: { t: number; titulo?: string }) {
  const k = (t % 240) / 240;
  return (
    <svg viewBox="0 0 160 90" className="absolute inset-0 size-full" preserveAspectRatio="xMidYMid slice" aria-hidden>
      <rect width="160" height="90" fill="#27414f" />
      <rect y="30" width="160" height="60" fill="#4d6a70" />
      <rect y="42" width="160" height="48" fill="#8f8d78" />
      <circle cx={96 + k * 22} cy={48 - k * 22} r="8" fill="#f1dcae" />
      <path d="M0 56 L22 42 L40 52 L64 34 L88 53 L112 40 L138 55 L160 46 V90 H0Z" fill="#33505a" />
      <path d="M0 66 L30 54 L58 66 L92 52 L124 66 L160 57 V90 H0Z" fill="#20383f" />
      <path d="M0 78 C40 68 70 82 104 73 S150 74 160 72 V90 H0Z" fill="#12242a" />
      {titulo && (
        <text x="10" y="80" fill="#f3f1ec" fontSize="6.4" fontFamily="Source Sans 3" fontWeight="600">
          {titulo}
        </text>
      )}
    </svg>
  );
}

/** Lo que ve la iglesia, con las medidas de DESIGN.md en partes de la pantalla. */
export function Proyeccion({ punto, negro, t = 0, fondo }: {
  punto: Punto | null; negro?: boolean; t?: number; fondo: Estado["fondo"];
}) {
  if (!punto || negro) return <div className="absolute inset-0 bg-black" />;
  const { cosa } = punto;
  const claro = fondo === "claro";
  if (cosa.tipo === "video") return <Paisaje t={t} titulo={cosa.titulo} />;
  if (cosa.tipo === "imagen") return <Paisaje t={170} />;
  const lamina = fondo === "lamina" && cosa.lamina ? laminas[`./img/${cosa.lamina}.jpg`] : undefined;
  const base = cn("absolute inset-0 [container-type:size]", claro ? "bg-white text-[#12171c]" : "bg-[#05090d] text-[#f3f1ec]");
  if (cosa.tipo === "cuenta")
    return (
      <div className={base}>
        <div className="absolute inset-0 flex flex-col items-center justify-center">
          <span className="text-[5cqh]">{cosa.detalle}</span>
          <span className="font-semibold leading-none tabular-nums text-[30cqh]">{reloj((cosa.segundos ?? 0) - t)}</span>
        </div>
      </div>
    );
  const texto = textoDe(punto);
  if (cosa.tipo === "portada") {
    const [iglesia, ciudad] = texto.split("\n");
    return (
      <div className={base}>
        <div className="absolute bottom-[12cqh] left-[6.2cqw] leading-tight">
          <div className="font-serif font-semibold text-[10cqh]">{iglesia}</div>
          <div className="mt-[1.5cqh] text-[4.4cqh]">{ciudad}</div>
        </div>
      </div>
    );
  }
  const n = partes(cosa.pantallas[punto.i]?.texto ?? "").length;
  return (
    <div className={base}>
      {lamina && <img src={lamina} alt="" className="absolute inset-y-0 right-0 h-full" />}
      <div className={cn("absolute inset-y-0 left-[6.2cqw] flex flex-col justify-center", lamina ? "w-[55cqw]" : "w-[82cqw]")}>
        <p className="font-serif leading-[1.3] text-pretty whitespace-pre-line text-[7.8cqh]">{texto}</p>
        {cosa.tipo !== "anuncio" && (
          <p className="mt-[3cqh] text-[3.7cqh]">
            <b className="font-semibold">{nombrePunto(punto)}</b>
            <span className="ml-[1.6cqh]">{n > 1 && `${punto.parte + 1} de ${n} · `}{cosa.detalle}</span>
          </p>
        )}
      </div>
    </div>
  );
}

export function Monitor({ className, children }: { className?: string; children: ReactNode }) {
  return <div className={cn("relative aspect-video overflow-hidden rounded-lg border border-linea bg-black", className)}>{children}</div>;
}
