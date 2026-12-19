import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { defineConfig } from "vite"

// the public server, run with scripts/dev.sh public; production serves both from one origin
const api = "http://127.0.0.1:8080"

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: { port: 5173, strictPort: true, proxy: { "/v1": api, "/site": api, "/polar": api } },
})
