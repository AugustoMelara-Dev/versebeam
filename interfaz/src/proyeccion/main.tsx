// La ventana de proyección. No tiene teclado, botones ni datos propios: dibuja
// el cuadro que manda Rust y, si no sabe qué va, queda en negro.
import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import "@/estilo.css";
import { CuadroDibujado } from "@/cuadro";
import { alCambiarCuadro, type Cuadro, pedirCuadro } from "@/nucleo";

function Proyeccion() {
  const [cuadro, poner] = useState<Cuadro>({ tipo: "negro" });
  useEffect(() => {
    // Primero se escucha y después se pregunta: un cambio en el medio no se pierde.
    let llego = false;
    const dejar = alCambiarCuadro((c) => {
      llego = true;
      poner(c);
    });
    void dejar.then(pedirCuadro).then((c) => llego || poner(c));
    return () => void dejar.then((f) => f());
  }, []);
  return <div className="fixed inset-0 cursor-none bg-black"><CuadroDibujado cuadro={cuadro} /></div>;
}

createRoot(document.getElementById("raiz")!).render(<Proyeccion />);
