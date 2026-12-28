import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

const aca = (r: string) => fileURLToPath(new URL(r, import.meta.url));

// `--mode propuestas`: un solo HTML con todo adentro, para abrirlo en Chrome sin
// instalar nada. El programa son las otras dos páginas: panel y proyección.
export default defineConfig(({ mode }) => {
  const propuestas = mode === "propuestas";
  return {
    plugins: [react(), tailwindcss(), ...(propuestas ? [viteSingleFile()] : [])],
    resolve: { alias: { "@": aca("./src") } },
    server: { port: 5173, strictPort: true },
    build: propuestas
      ? { outDir: "dist-propuestas", assetsInlineLimit: 100_000_000, rollupOptions: { input: aca("./propuestas.html") } }
      : { rollupOptions: { input: { panel: aca("./index.html"), proyeccion: aca("./proyeccion.html") } } },
  };
});
