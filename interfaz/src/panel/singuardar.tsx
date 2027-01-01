// Lo que no llega al disco se ve mientras dure: un aviso lo tapa la tecla
// siguiente. Es una línea sobre el pie, que ocupa su lugar y no tapa nada.
import { HardDrive } from "lucide-react";
import { usar } from "@/nucleo";

export function SinGuardar() {
  const x = usar("sinGuardar");
  if (!x) return null;
  return (
    <div role="status" data-sin-guardar title={`${x.texto} ${x.falta}`} className="flex min-h-7 shrink-0 items-center gap-2 border-t border-linea px-5 py-1 text-sm leading-[1.25] text-aviso">
      <HardDrive className="size-4 shrink-0" strokeWidth={1.75} aria-hidden />
      <span className="line-clamp-2">{x.texto}</span>
    </div>
  );
}
