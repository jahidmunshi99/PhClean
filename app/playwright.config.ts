import { defineConfig } from '@playwright/test'

/** Tests of the interface in a browser, with the real engine and made-up files behind it. */
export default defineConfig({
  testDir: 'e2e',
  outputDir: 'node_modules/.cache/e2e',
  fullyParallel: true,
  workers: process.env.CI ? 2 : 4,
  timeout: 30_000,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  use: {
    actionTimeout: 5_000,
    baseURL: 'http://localhost:5198',
    viewport: { width: 1200, height: 800 },
    launchOptions: { executablePath: process.env.CHROMIUM || undefined },
  },
  webServer: { command: 'npx vite preview', url: 'http://localhost:5198', reuseExistingServer: !process.env.CI },
})
