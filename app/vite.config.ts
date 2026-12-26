import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

const policy = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:"

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5199, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/service/**'] } },
  // The browser tests run with the same content policy as the window.
  preview: { port: 5198, strictPort: true, headers: { 'Content-Security-Policy': policy } },
  // The strict content policy allows no data: addresses, so small files stay files.
  build: { target: ['chrome120', 'safari17'], assetsInlineLimit: 0 },
})
