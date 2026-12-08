import { defineConfig, devices } from '@playwright/test';
import brands from './e2e-site/brands.json' with { type: 'json' };

/**
 * Public-site conformance (FD-27, first run "two brands, one page"): the real
 * `ground` binary (`GROUND_BIN`) serves the professional pack's home page
 * under three deliberately different brands, plus a fourth site for the
 * draft → preview → publish flow. Chromium only and offline: any request
 * that leaves the site fails the test.
 *
 * Screenshot baselines are Linux-only, made in the Playwright image CI uses
 * (`pnpm e2e:site:update` builds a Linux binary and runs there).
 */
const ids = Object.keys(brands).filter((k) => !k.startsWith('$'));

export default defineConfig({
	testDir: 'e2e-site',
	snapshotPathTemplate: '{testDir}/__screenshots__/{testFilePath}/{arg}{ext}',
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: 0,
	reporter: process.env.CI ? [['list'], ['html', { open: 'never', outputFolder: 'playwright-site-report' }]] : 'list',
	outputDir: 'test-results-site',
	expect: {
		toHaveScreenshot: { animations: 'disabled', caret: 'hide', maxDiffPixelRatio: 0.002 }
	},
	use: { locale: 'fa-IR', timezoneId: 'Asia/Tehran', trace: 'retain-on-failure' },
	projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
	webServer: ids.map((id) => ({
		command: `node e2e-site/serve.mjs ${id}`,
		url: `http://127.0.0.1:${(brands as Record<string, { port: number }>)[id].port}/`,
		reuseExistingServer: false,
		timeout: 60_000
	}))
});
