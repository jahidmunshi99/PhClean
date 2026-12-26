import react from '@vitejs/plugin-react'
import { defineConfig, type Plugin } from 'vite'
import { licenses } from '../tools/licenses.mjs'

const policy = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:"

/** Puts the licenses of others into the program. */
const others: Plugin = {
  name: 'licenses',
  resolveId: (id) => (id === 'virtual:licenses' ? '\0licenses' : null),
  load: (id) => (id === '\0licenses' ? `export default JSON.parse(${JSON.stringify(JSON.stringify(licenses()))})` : null),
}

export default defineConfig({
  plugins: [react(), others],
  clearScreen: false,
  server: { port: 5199, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/service/**'] } },
  // The browser tests run with the same content policy as the window.
  preview: { port: 5198, strictPort: true, headers: { 'Content-Security-Policy': policy } },
  // The strict content policy allows no data: addresses, so small files stay files.
  build: { target: ['chrome120', 'safari17'], assetsInlineLimit: 0, chunkSizeWarningLimit: 1000 },
})
