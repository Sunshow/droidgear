import path from 'path'
import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'

export default defineConfig({
  // No `@rolldown/plugin-babel` + React Compiler preset here on purpose: the
  // compiler only adds memoization (it does not change behaviour), and running
  // it over every test module graph costs ~9s per suite run. `vite build`
  // still applies it, so the shipped bundle is compiler output.
  plugins: [react()],
  test: {
    globals: true,
    environment: 'jsdom',
    // Heavy dialogs (ProviderDialog with the model registry) run close to 1s
    // alone and past 5s when the whole suite saturates the machine; the
    // default 5s budget turned that load into intermittent "timed out"
    // failures rather than real assertion failures.
    testTimeout: 15000,
    env: {
      DROIDGEAR_DISABLE_UPDATE_CHECK: '',
    },
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.{test,spec}.{js,mjs,cjs,ts,mts,cts,jsx,tsx}'],
    exclude: [
      'node_modules',
      'dist',
      'src-tauri',
      '.git',
      '.cache',
      'build',
    ],
    coverage: {
      provider: 'v8',
      thresholds: {
        lines: 60,
        functions: 60,
        branches: 60,
      },
    },
  },
  resolve: {
    alias: {
      '@': path.resolve(import.meta.dirname, './src'),
      'tauri-pty': path.resolve(
        import.meta.dirname,
        './node_modules/tauri-pty/dist/index.es.js'
      ),
    },
  },
})
