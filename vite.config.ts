import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1433, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/engine/**'] } },
  build: { target: 'chrome120', chunkSizeWarningLimit: 1500 },
  test: { include: ['tests/ui/**/*.test.ts'] },
});
