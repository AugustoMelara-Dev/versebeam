// Probar el sonido antes del culto. Suena acá, en el panel, como la música: por
// la salida de la computadora, que es la misma de los videos. No pasa por Rust
// ni toca el proyector.
import { Volume2 } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { usarDe } from "@/nucleo";
import { MAC } from "@/teclas";
import { t } from "@/textos";

/** Dos notas suaves, una tras otra. La subida y la bajada evitan el chasquido. */
async function sonar() {
  const c = new AudioContext();
  await c.resume();
  const volumen = c.createGain();
  volumen.connect(c.destination);
  const ya = c.currentTime + 0.05;
  volumen.gain.setValueAtTime(0, ya);
  volumen.gain.linearRampToValueAtTime(0.2, ya + 0.06);
  volumen.gain.setValueAtTime(0.2, ya + 0.9);
  volumen.gain.linearRampToValueAtTime(0, ya + 1.2);
  const nota = c.createOscillator();
  nota.frequency.setValueAtTime(440, ya);
  nota.frequency.setValueAtTime(587.33, ya + 0.5);
  nota.connect(volumen);
  nota.onended = () => void c.close();
  nota.start(ya);
  nota.stop(ya + 1.25);
}

export function ProbarSonido() {
  const [probado, anotar] = useState(false);
  const sinMusica = usarDe("estado", (e) => e.volumenMusica === 0);
  const sinVideo = usarDe("estado", (e) => e.volumen === 0);
  const revisar = ["sonido.volumen", "sonido.cable", MAC ? "sonido.salida_mac" : "sonido.salida", sinMusica && "sonido.musica_en_cero", sinVideo && "sonido.video_en_cero"];
  return (
    <>
      <div><Button variant="outline" onClick={() => { anotar(true); sonar().catch(console.error); }}><Volume2 strokeWidth={1.75} />{t("sonido.probar")}</Button></div>
      {probado && (
        <div role="status" className="text-sm text-tinta">
          <p className="font-semibold text-blanco">{t("sonido.si_no")}</p>
          <ul className="mt-1.5 flex list-disc flex-col gap-1.5 pl-5">
            {revisar.map((x) => x && <li key={x}>{t(x)}</li>)}
          </ul>
        </div>
      )}
    </>
  );
}
