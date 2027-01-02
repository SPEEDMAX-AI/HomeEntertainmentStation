import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// The mock app is a render target, not a website: the export renders the built
// page straight from file://, so every URL in the build has to be relative.
// Same stack and shape as apps/web-launcher-mock (React 19 + Vite 7).
export default defineConfig({
  base: './',
  plugins: [react()],
  server: {
    fs: {
      // mock.css @imports the design system and points at its wallpaper, and the
      // fixtures use its fonts and artwork - all of them live in
      // apps/web-launcher-mock, outside this app directory.
      allow: [fileURLToPath(new URL('../../../..', import.meta.url))],
    },
    watch: {
      ignored: ['**/artifacts/**', '**/android-tv/**', '**/dist/**', '**/node_modules/**', '**/out/**'],
    },
  },
  build: {
    // Chrome is the only renderer and it is current. Pinning both targets keeps
    // esbuild from lowering or minifying the frames' CSS, so the exported sheet
    // computes exactly like the hand-written frames' mock.css does.
    target: 'chrome120',
    cssTarget: 'chrome120',
    cssMinify: false,
    assetsInlineLimit: 0,
    outDir: 'dist',
  },
});
