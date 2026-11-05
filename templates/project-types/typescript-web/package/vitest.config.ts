import { defineConfig } from "vitest/config";

/**
 * Test configuration for the app.
 *
 * This config stands alone rather than extending `vite.config.ts`, so the app's
 * plugins (React, the TanStack Router generator) do not run during tests. The
 * repository's own tooling under `scripts/` has its own run
 * (`pnpm test:scripts`), so this one covers `src/` only, and a fresh app with
 * no tests yet still passes. Component tests need a DOM: install `jsdom` plus a
 * DOM testing library and set `environment: "jsdom"` when you write the first
 * one.
 */
export default defineConfig({
  test: {
    environment: "node",
    include: ["src/**/*.test.{ts,tsx}"],
    passWithNoTests: true,
  },
});
