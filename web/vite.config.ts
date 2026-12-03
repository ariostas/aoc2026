import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'node:path';

export default defineConfig({
  base: './',
  plugins: [react()],
  server: {
    fs: {
      // Allow importing repo solutions/ and inputs/ directly via ?raw
      allow: [path.resolve(__dirname, '..')],
    },
  },
  optimizeDeps: {
    exclude: ['rv32-sim'],
  },
});
