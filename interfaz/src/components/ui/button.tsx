import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"
import { cn } from "cn"
import { Slot } from "radix-ui"

const buttonVariants = cva(
  "group/button inline-flex shrink-0 items-center justify-center rounded-lg border border-transparent text-[15px] font-semibold whitespace-nowrap transition-colors duration-100 outline-none select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-celeste disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
  {
    variants: {
      variant: {
        // La acción del momento: una sola por pantalla.
        default:
          "bg-blanco text-negro transition-none hover:bg-white active:bg-tinta disabled:border-linea disabled:bg-caja2 disabled:text-gris",
        outline:
          "border-linea2 bg-transparent font-normal text-tinta hover:border-gris hover:bg-caja2 active:bg-caja3 aria-pressed:border-gris aria-pressed:bg-caja3 aria-pressed:text-blanco disabled:border-linea disabled:text-gris",
        ghost:
          "font-normal text-tenue hover:bg-caja2 hover:text-blanco active:bg-caja3 aria-expanded:bg-caja2 aria-expanded:text-blanco disabled:text-linea2",
      },
      size: {
        default: "h-[38px] gap-2 px-3.5",
        sm: "h-8 gap-1.5 px-2.5 text-sm",
        lg: "h-12 gap-2.5 px-5 text-base",
        icon: "size-[38px]",
        "icon-sm": "size-8",
      },
    },
    defaultVariants: { variant: "default", size: "default" },
  }
)

function Button({
  className,
  variant = "default",
  size = "default",
  asChild = false,
  ...props
}: React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean
  }) {
  const Comp = asChild ? Slot.Root : "button"

  return (
    <Comp
      data-slot="button"
      data-variant={variant}
      data-size={size}
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  )
}

export { Button, buttonVariants }
