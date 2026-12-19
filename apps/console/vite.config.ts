import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { defineConfig } from "vite"

// the staff server, run with scripts/dev.sh staff; production serves both from one origin
export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: { port: 5174, strictPort: true, proxy: { "/staff": "http://127.0.0.1:8081" } },
})
