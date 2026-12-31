import { cn } from "cn";
import { Slider as S } from "radix-ui";
import { type ComponentProps, useState } from "react";

/** Un deslizador. Mientras se arrastra manda el dedo: lo que llega de afuera
 *  no lo mueve. */
function Slider({ className, value = 0, max = 100, step = 1, alMover, alSoltar, ...props }: {
  value?: number;
  alMover: (v: number) => void;
  /** Al terminar de arrastrar, o con cada tecla. */
  alSoltar?: () => void;
} & Omit<ComponentProps<typeof S.Root>, "value" | "defaultValue" | "onValueChange">) {
  const [propio, poner] = useState<number | null>(null);
  return (
    <S.Root
      {...props} max={max} step={step} value={[propio ?? Math.min(value, max)]}
      onValueChange={([v = 0]) => { poner(v); alMover(v); }}
      onValueCommit={() => { poner(null); alSoltar?.(); }}
      className={cn("group/slider relative flex h-6 w-full touch-none items-center select-none", className)}
    >
      <S.Track className="relative h-1 grow overflow-hidden rounded-full bg-linea2 group-data-disabled/slider:bg-linea">
        <S.Range className="absolute h-full bg-blanco group-data-disabled/slider:bg-gris" />
      </S.Track>
      <S.Thumb
        aria-label={props["aria-label"]}
        className="block size-3.5 rounded-full bg-blanco outline-offset-2 group-data-disabled/slider:bg-gris hover:ring-4 hover:ring-blanco/15 active:ring-4 active:ring-blanco/25"
      />
    </S.Root>
  );
}

export { Slider };
