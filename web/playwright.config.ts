import { defineConfig } from '@playwright/test';

// E2E runs against the production build served by `vite preview` so
// startup/FPS measurements reflect the shipped artifact (ADR-0005).
// Prerequisite: scripts/build-wasm.sh (regenerates public/pkg) and
// `npm run build`.
export default defineConfig({
  testDir: './e2e',
  timeout: 120_000,
  retries: 0,
  workers: 1,
  reporter: [['list']],
  use: {
    baseURL: 'http://127.0.0.1:4173',
    headless: true,
    viewport: { width: 1280, height: 800 },
  },
  webServer: {
    command: 'npm run preview',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: true,
    timeout: 30_000,
  },
});
