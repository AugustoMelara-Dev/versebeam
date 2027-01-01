import { cn } from "cn";
import type { LucideIcon } from "lucide-react";
import { DropdownMenu as M } from "radix-ui";
import type { ComponentProps, ReactNode } from "react";
import { Kbd } from "./kbd";

/** Al cerrarse, el foco vuelve al buscador: lo que se escribe va siempre ahí.
 *  Si la opción abrió un cuadro, el foco es del cuadro. */
const alBuscador = (ev: Event) => {
  ev.preventDefault();
  if (document.querySelector("[role=dialog]")) return;
  document.querySelector<HTMLInputElement>("[data-buscador]")?.focus({ preventScroll: true });
};

function Menu({ boton, children, ...props }: { boton: ReactNode } & ComponentProps<typeof M.Content>) {
  return (
    <M.Root modal={false}>
      <M.Trigger asChild>{boton}</M.Trigger>
      <M.Portal>
        <M.Content
          sideOffset={6} collisionPadding={8} onCloseAutoFocus={alBuscador} {...props}
          className={cn("z-50 max-h-(--radix-dropdown-menu-content-available-height) min-w-52 overflow-y-auto rounded-xl border border-linea2 bg-caja2 p-1.5 transition-none duration-100 data-open:animate-in data-open:fade-in-0", props.className)}
        >
          {children}
        </M.Content>
      </M.Portal>
    </M.Root>
  );
}

const FILA =
  "relative flex h-9 items-center gap-3 rounded-lg px-2.5 text-[15px] text-tinta outline-none data-highlighted:bg-caja3 data-highlighted:text-blanco data-disabled:text-gris [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-tenue data-disabled:[&_svg]:text-linea2";

function Opcion({ icono: I, tecla, children, className, ...props }: { icono?: LucideIcon; tecla?: string } & ComponentProps<typeof M.Item>) {
  return (
    <M.Item className={cn(FILA, className)} {...props}>
      {I && <I strokeWidth={1.75} aria-hidden />}
      <span className="flex-1 truncate">{children}</span>
      {tecla && <Kbd>{tecla}</Kbd>}
    </M.Item>
  );
}

/** Una de varias: la elegida lleva un punto celeste. */
function Eleccion({ si, muestra, children, className, ...props }: { si: boolean; muestra?: ReactNode } & ComponentProps<typeof M.CheckboxItem>) {
  return (
    <M.CheckboxItem checked={si} className={cn(FILA, className)} {...props}>
      {muestra}
      <span className="flex-1 truncate">{children}</span>
      <i className={cn("size-2 rounded-full", si && "bg-celeste")} />
    </M.CheckboxItem>
  );
}

const Titulo = (p: ComponentProps<typeof M.Label>) => <M.Label {...p} className="px-2.5 pt-1.5 pb-1 text-[13px] text-tenue" />;
const Raya = () => <M.Separator className="mx-1 my-1.5 h-px bg-linea2" />;

export { Eleccion, Menu, Opcion, Raya, Titulo };
