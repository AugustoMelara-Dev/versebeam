import { cn } from "cn";
import type { Cuadro } from "./nucleo";

const laminas = import.meta.glob<string>("../../laminas/img/*.jpg", { eager: true, import: "default", query: "?url" });

/** Un cuadro de la proyección. Los renglones van donde los midió el núcleo:
 *  la página no corta ni acomoda texto. */
export function CuadroDibujado({ cuadro }: { cuadro: Cuadro }) {
  if (cuadro.tipo === "negro") return <div className="absolute inset-0 bg-black" />;
  if (cuadro.tipo === "portada")
    return (
      <div className="absolute inset-0 flex flex-col justify-end bg-[#05090d] p-[6.2%] text-[#f3f1ec] [container-type:inline-size]">
        <p className="font-serif text-[5.6cqw] leading-tight font-semibold">{cuadro.nombre}</p>
        <p className="text-[2.6cqw]">{cuadro.ciudad}</p>
      </div>
    );
  const lamina = cuadro.lamina && laminas[`../../laminas/img/${cuadro.lamina}.jpg`];
  return (
    <div className={cn("absolute inset-0 overflow-hidden [container-type:inline-size]", cuadro.fondo === "claro" ? "bg-white text-[#12171c]" : "bg-[#05090d] text-[#f3f1ec]")}>
      {lamina && <img src={lamina} alt="" className="absolute inset-y-0 right-0 h-full" />}
      {cuadro.renglones.map((r, i) => (
        <span
          key={i}
          className="absolute whitespace-pre"
          style={{
            left: `${r.x * 100}cqw`, top: `${r.y * 100}cqw`, fontSize: `${r.tam * 100}cqw`,
            lineHeight: `${r.alto * 100}cqw`, fontFamily: r.familia, fontWeight: r.peso,
          }}
        >
          {r.texto}
        </span>
      ))}
    </div>
  );
}
