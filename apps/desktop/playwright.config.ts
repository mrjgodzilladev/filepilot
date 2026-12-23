import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

// No ambiente validado o Chromium do sistema fica em /usr/bin/chromium. Em CI
// (ou em outra máquina) usa-se o navegador instalado pelo Playwright, salvo se
// PLAYWRIGHT_CHROMIUM apontar para outro executável.
const systemChromium = "/usr/bin/chromium";
const executablePath =
  process.env.PLAYWRIGHT_CHROMIUM ??
  (existsSync(systemChromium) ? systemChromium : undefined);

export default defineConfig({
  testDir: "./tests",
  timeout: 30_000,
  fullyParallel: false,
  reporter: [["list"]],
  use: {
    baseURL: "http://localhost:1420",
    launchOptions: executablePath ? { executablePath } : {},
    trace: "off",
  },
  webServer: {
    command: "npm run dev",
    url: "http://localhost:1420",
    reuseExistingServer: true,
    timeout: 30_000,
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
