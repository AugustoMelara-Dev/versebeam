import { cn } from "cn";
import { Switch, ToggleGroup } from "radix-ui";
import { type ComponentProps, type ReactNode, useId } from "react";

const CAJA =
  "w-full rounded-lg border border-linea2 bg-negro px-3 text-blanco outline-none select-text placeholder:text-tenue hover:border-gris focus:border-celeste aria-invalid:border-aviso disabled:border-linea disabled:text-gris";

/** Un campo con su nombre arriba y, si algo está mal, qué. */
function Etiqueta({ nombre, ayuda, error, children }: { nombre: ReactNode; ayuda?: ReactNode; error?: string | null; children: (id: string) => ReactNode }) {
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-sm text-tinta">{nombre}</label>
      {children(id)}
      {error ? <p role="alert" className="text-sm text-aviso">{error}</p> : ayuda && <p className="text-sm text-tenue">{ayuda}</p>}
    </div>
  );
}

type Comun = { nombre: ReactNode; ayuda?: ReactNode; error?: string | null };

function Campo({ nombre, ayuda, error, className, ...p }: Comun & ComponentProps<"input">) {
  return (
    <Etiqueta nombre={nombre} ayuda={ayuda} error={error}>
      {(id) => <input id={id} autoComplete="off" spellCheck={false} aria-invalid={!!error} {...p} className={cn(CAJA, "h-[38px]", className)} />}
    </Etiqueta>
  );
}

function CampoLargo({ nombre, ayuda, error, className, ...p }: Comun & ComponentProps<"textarea">) {
  return (
    <Etiqueta nombre={nombre} ayuda={ayuda} error={error}>
      {(id) => <textarea id={id} spellCheck={false} aria-invalid={!!error} {...p} className={cn(CAJA, "resize-none py-2 leading-[1.45]", className)} />}
    </Etiqueta>
  );
}

function Interruptor({ nombre, si, alCambiar, disabled }: { nombre: ReactNode; si: boolean; alCambiar: (si: boolean) => void; disabled?: boolean }) {
  const id = useId();
  return (
    <div className="flex min-h-9 items-center gap-4">
      <label htmlFor={id} aria-disabled={disabled} className={cn("flex-1", disabled ? "text-gris" : "text-tinta")}>{nombre}</label>
      <Switch.Root
        id={id} checked={si} onCheckedChange={alCambiar} disabled={disabled}
        className="h-6 w-10 shrink-0 rounded-full border border-gris bg-caja2 p-[3px] transition-colors duration-100 hover:border-tenue disabled:border-linea data-[state=checked]:border-blanco data-[state=checked]:bg-blanco"
      >
        <Switch.Thumb className="block size-4 rounded-full bg-tenue transition-transform duration-100 data-[state=checked]:translate-x-4 data-[state=checked]:bg-negro data-disabled:bg-linea2" />
      </Switch.Root>
    </div>
  );
}

/** Una de pocas, a la vista. */
function Elegir<V extends string>({ nombre, valor, opciones, alElegir, className }: {
  nombre: string; valor: V; opciones: readonly (readonly [V, ReactNode])[]; alElegir: (v: V) => void; className?: string;
}) {
  return (
    <ToggleGroup.Root
      type="single" value={valor} aria-label={nombre} onValueChange={(v) => v && alElegir(v as V)}
      className={cn("flex gap-0.5 rounded-lg border border-linea2 bg-negro p-0.5", className)}
    >
      {opciones.map(([v, texto]) => (
        <ToggleGroup.Item key={v} value={v} className="h-8 flex-1 rounded-md px-3 text-sm whitespace-nowrap text-tenue hover:text-blanco data-[state=on]:bg-caja3 data-[state=on]:font-semibold data-[state=on]:text-blanco">
          {texto}
        </ToggleGroup.Item>
      ))}
    </ToggleGroup.Root>
  );
}

export { Campo, CampoLargo, Elegir, Interruptor };
