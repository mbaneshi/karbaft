import { defineConfig, devices } from '@playwright/test';
import type { Options } from './e2e/fixtures';

/**
 * Dashboard kit end-to-end gate (W1-B): screenshots of the frame and the
 * kit gallery at 360 and 1280 px in light and dark, axe, and keyboard
 * checks. Chromium only and offline: the built dashboard is served by
 * `vite preview`, every `/v1` call is answered by `e2e/fixtures.ts`, and
 * any request to another origin fails the test.
 *
 * Screenshot baselines are made on Linux in the Playwright image, the same
 * one CI runs (`pnpm e2e:docker`, `pnpm e2e:update`); fonts render
 * differently on macOS, so run screenshots through Docker locally.
 */
export default defineConfig<Options>({
	testDir: 'e2e',
	snapshotPathTemplate: '{testDir}/__screenshots__/{testFilePath}/{arg}{ext}',
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: 0,
	// Our own runner has an old processor: a long test there takes up to 40 s.
	timeout: process.env.CI ? 90_000 : 30_000,
	reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
	expect: {
		toHaveScreenshot: { animations: 'disabled', caret: 'hide', maxDiffPixelRatio: 0.002 }
	},
	use: {
		baseURL: 'http://localhost:4173',
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran',
		// Recording every test costs CPU even when the trace is thrown away, so CI
		// records none: run a failed test again with `--trace on`.
		trace: process.env.CI ? 'off' : 'retain-on-failure'
	},
	projects: [
		{ name: 'chromium', use: { ...devices['Desktop Chrome'] } },
		// Draws every screen that has a document from that document (UI primitives stage 6b-2),
		// against the same baselines: `snapshotPathTemplate` holds no project name. It never
		// writes a baseline: `--update-snapshots` always goes with `--project=chromium`.
		{
			name: 'chromium-tree',
			testMatch: /(bazdid|patterns|daftar-table|screens)\.spec\.ts$/,
			use: { ...devices['Desktop Chrome'], tree: true }
		}
	],
	webServer: {
		command: 'node_modules/.bin/vite build && node_modules/.bin/vite preview --port 4173 --strictPort',
		url: 'http://localhost:4173/admin/',
		reuseExistingServer: !process.env.CI,
		timeout: 180_000
	}
});
