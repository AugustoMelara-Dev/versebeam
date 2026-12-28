import { cn } from "cn"

/** Una tecla dibujada como en la página: borde gris y base más gruesa. */
function Kbd({ className, ...props }: React.ComponentProps<"kbd">) {
  return (
    <kbd
      data-slot="kbd"
      className={cn(
        "pointer-events-none inline-flex h-5 w-fit shrink-0 min-w-5 items-center justify-center rounded-[5px] border border-b-2 border-linea2 bg-caja2 px-1.5 font-mono text-[11px] leading-none font-semibold text-tinta whitespace-nowrap select-none",
        className
      )}
      {...props}
    />
  )
}

export { Kbd }
