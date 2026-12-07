// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { host: 'localhost', port: 1420, strictPort: true },
});
