// La primera pantalla del celular y de la tablet.
import { type FormEvent, useState } from "react";
import { Button } from "@/components/ui/button";
import { entrar } from "@/red";
import icono from "@/pieza/icono.svg";
import { t } from "@/textos";

export function Pin() {
  const [pin, poner] = useState("");
  const [mal, decir] = useState<string | null>(null);
  const [espera, esperar] = useState(false);
  const probar = async (valor: string) => {
    if (espera) return;
    esperar(true);
    const e = await entrar(valor);
    esperar(false);
    if (!e) return;
    decir(t(...e));
    poner("");
  };
  const mandar = (ev: FormEvent) => {
    ev.preventDefault();
    void probar(pin);
  };
  return (
    <form onSubmit={mandar} className="mx-auto flex h-full max-w-sm flex-col justify-center gap-4 px-6 pb-[20vh]">
      <img src={icono} alt="Versebeam" className="size-12" />
      <label htmlFor="pin" className="font-serif text-2xl leading-tight text-blanco">{t("celular.pin")}</label>
      <input
        id="pin" value={pin} inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]*" maxLength={6} autoFocus aria-invalid={!!mal}
        onChange={(ev) => {
          const v = ev.target.value.replace(/\D/g, "").slice(0, 6);
          poner(v);
          if (v) decir(null);
          if (v.length === 6) void probar(v);
        }}
        className="h-16 w-full rounded-lg border border-linea2 bg-negro text-center font-mono text-3xl tracking-[0.3em] text-blanco outline-none select-text focus:border-celeste aria-invalid:border-aviso"
      />
      <p role="alert" className="min-h-6 text-aviso">{mal}</p>
      <Button size="lg" disabled={pin.length < 6 || espera}>{t("celular.entrar")}</Button>
    </form>
  );
}
