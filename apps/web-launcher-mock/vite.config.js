import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  server: {
    watch: {
      ignored: ['**/artifacts/**', '**/android-tv/**', '**/dist/**', '**/node_modules/**'],
    },
  },
});
