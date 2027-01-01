import { cpSync } from "node:fs";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

const aca = (r: string) => fileURLToPath(new URL(r, import.meta.url));

/** Lo que pdf.js lee aparte: alfabetos, letras y descompresores. */
const datosDePdf = (dist: string): Plugin => ({
  name: "datos-de-pdf",
  closeBundle() {
    for (const d of ["cmaps", "standard_fonts", "wasm", "iccs"])
      cpSync(aca(`./node_modules/pdfjs-dist/${d}`), aca(`./${dist}/pdf/${d}`), { recursive: true });
  },
});

// `--mode propuestas`: un solo HTML con todo adentro, para abrirlo en Chrome sin
// instalar nada. `--mode navegador`: el programa servido por
// `examples/navegador.rs`, más la colección de componentes; es para probar.
export default defineConfig(({ mode }) => {
  const propuestas = mode === "propuestas";
  const navegador = mode === "navegador";
  const dist = navegador ? "dist-navegador" : "dist";
  const paginas = { panel: aca("./index.html"), proyeccion: aca("./proyeccion.html"), plataforma: aca("./plataforma.html"), celular: aca("./celular.html"), transmision: aca("./transmision.html") };
  return {
    plugins: [react(), tailwindcss(), ...(propuestas ? [viteSingleFile()] : [datosDePdf(dist)])],
    resolve: { alias: { "@": aca("./src") } },
    server: { port: 5173, strictPort: true, fs: { allow: [".."] } },
    build: propuestas
      ? { outDir: "dist-propuestas", assetsInlineLimit: 100_000_000, rollupOptions: { input: aca("./propuestas.html") } }
      : {
          outDir: dist,
          chunkSizeWarningLimit: 1200,
          rollupOptions: { input: navegador ? { ...paginas, componentes: aca("./componentes.html") } : paginas },
        },
  };
});
