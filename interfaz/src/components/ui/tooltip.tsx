import { cn } from "cn";
import { Tooltip as T } from "radix-ui";
import type { ReactElement, ReactNode } from "react";
import { Kbd } from "./kbd";

export const Pistas = (p: { children: ReactNode }) => <T.Provider delayDuration={350} skipDelayDuration={150} {...p} />;

/** Qué hace un botón, y con qué tecla. Sale al quedarse encima. */
export function Pista({ texto, tecla, lado = "bottom", children }: { texto: ReactNode; tecla?: string; lado?: "top" | "bottom" | "left" | "right"; children: ReactElement }) {
  return (
    <T.Root>
      <T.Trigger asChild>{children}</T.Trigger>
      <T.Portal>
        <T.Content
          side={lado} sideOffset={6} collisionPadding={8}
          className={cn("z-[60] flex max-w-72 items-center gap-2.5 rounded-lg border border-linea2 bg-caja3 px-2.5 py-1.5 text-sm text-tinta select-none transition-none data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0 data-[state=delayed-open]:duration-100")}
        >
          {texto}
          {tecla && <Kbd>{tecla}</Kbd>}
        </T.Content>
      </T.Portal>
    </T.Root>
  );
}
