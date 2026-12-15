import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

// Tjeneren serverer index.html på / og resten under /flate/.
export default defineConfig({
  base: '/flate/',
  plugins: [svelte()],
})
