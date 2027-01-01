import { cn } from "cn";
import { X } from "lucide-react";
import { Dialog as D } from "radix-ui";
import type { ComponentProps, ReactNode } from "react";
import { t } from "@/textos";
import { Button } from "./button";

/** Un cuadro sobre el panel. Esc y la X lo cierran; un clic afuera, no: lo
 *  escrito no se pierde por un clic de más. */
export function Dialogo({ titulo, ayuda, alCerrar, className, children, sinX, ...props }: {
  titulo: ReactNode;
  ayuda?: ReactNode;
  alCerrar: () => void;
  sinX?: boolean;
} & Omit<ComponentProps<typeof D.Content>, "title">) {
  return (
    <D.Root open onOpenChange={(si) => si || alCerrar()}>
      <D.Portal>
        <D.Overlay className="fixed inset-0 z-40 bg-black/65 transition-none duration-100 data-open:animate-in data-open:fade-in-0" />
        <D.Content
          onInteractOutside={(ev) => ev.preventDefault()}
          onCloseAutoFocus={(ev) => {
            ev.preventDefault();
            document.querySelector<HTMLInputElement>("[data-buscador]")?.focus({ preventScroll: true });
          }}
          {...(ayuda ? {} : { "aria-describedby": undefined })}
          {...props}
          className={cn(
            "fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100vh-48px)] w-[480px] max-w-[calc(100vw-48px)] -translate-1/2 flex-col rounded-2xl border border-linea2 bg-caja outline-none transition-none duration-100 data-open:animate-in data-open:fade-in-0",
            className,
          )}
        >
          <header className="flex shrink-0 items-start gap-4 px-6 pt-5 pb-1">
            <div className="flex-1">
              <D.Title className="font-serif text-[22px] leading-tight text-blanco">{titulo}</D.Title>
              {ayuda && <D.Description className="mt-1.5 text-tenue">{ayuda}</D.Description>}
            </div>
            {!sinX && <D.Close asChild><Button variant="ghost" size="icon-sm" className="-mt-1 -mr-2" aria-label={t("cerrar")}><X /></Button></D.Close>}
          </header>
          {children}
        </D.Content>
      </D.Portal>
    </D.Root>
  );
}

export const Cuerpo = ({ className, ...p }: ComponentProps<"div">) => <div {...p} className={cn("flex flex-1 flex-col gap-4 overflow-y-auto px-6 py-4", className)} />;
export const Botones = ({ className, ...p }: ComponentProps<"footer">) => (
  <footer {...p} className={cn("flex shrink-0 items-center justify-end gap-2 border-t border-linea px-6 py-4", className)} />
);
