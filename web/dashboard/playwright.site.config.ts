import { defineConfig, devices } from '@playwright/test';
import brands from './e2e-site/brands.json' with { type: 'json' };

/**
 * Public-site conformance (FD-27, first run "two brands, one page"): the real
 * `karb` binary (`KARB_BIN`) serves the professional pack's home page
 * under three deliberately different brands, plus a fourth site for the
 * draft → preview → publish flow. Chromium only and offline: any request
 * that leaves the site fails the test.
 *
 * Screenshot baselines are Linux-only, made in the Playwright image CI uses
 * (`pnpm e2e:site:update` builds a Linux binary and runs there).
 */
const ids = Object.keys(brands).filter((k) => !k.startsWith('$'));
/** The proof sites (UI primitives stage 5e): a pack each, no theme package. */
export const PROOF_PORTS = { storefront: 4309, houshkar: 4310, dental: 4313 } as const;
/** The dental pack once more, for a page of bands (band-joins.spec.ts). */
export const BANDS_PORT = 4315;
/** The shop pages (shop step 1): the mobile-shop pack with its pictures. */
export const SHOP_PORT = 4312;
/** Two brands once more with visitor sign-in on (member.spec.ts): the brand's port + 20. */
export const MEMBER_PORTS = { karbaft: 4321, law: 4322 } as const;

/** A brand once more with the sample marker (sample.spec.ts): the brand's port + 40. */
export const SAMPLE_PORT = 4341;

/**
 * Two halves of about equal time, so that two machines can each take one:
 * `E2E_HALF=1` or `E2E_HALF=2`; unset runs everything. Balanced by measured
 * seconds, not by number of files. `--shard` cannot do this here: the `menu`
 * project depends on `chromium`, so one shard would get every test. Half 2 is
 * every file not listed below, so a new file is never left out.
 */
const FIRST_HALF = [
	'drawing', 'frame', 'full-width', 'layout', 'long-text', 'looks',
	'member', 'motion', 'offer', 'proof', 'two-brands'
].map((name) => `**/${name}.spec.ts`);
const HALF = process.env.E2E_HALF;
if (HALF && HALF !== '1' && HALF !== '2') throw new Error('E2E_HALF is 1 or 2');

export default defineConfig({
	testDir: 'e2e-site',
	snapshotPathTemplate: '{testDir}/__screenshots__/{testFilePath}/{arg}{ext}',
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: 0,
	// Our own runner has an old processor: a long test there takes up to 40 s.
	timeout: process.env.CI ? 90_000 : 30_000,
	reporter: process.env.CI ? [['list'], ['html', { open: 'never', outputFolder: 'playwright-site-report' }]] : 'list',
	outputDir: 'test-results-site',
	expect: {
		toHaveScreenshot: { animations: 'disabled', caret: 'hide', maxDiffPixelRatio: 0.002 }
	},
	use: {
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran',
		// Recording every test costs CPU even when the trace is thrown away, so CI
		// records none: run a failed test again with `--trace on`.
		trace: process.env.CI ? 'off' : 'retain-on-failure'
	},
	// `header-stay` changes the menu of a brand's site that other pages are drawn
	// on, so it runs alone, after them.
	projects: [
		{
			name: 'chromium',
			testMatch: HALF === '1' ? FIRST_HALF : undefined,
			testIgnore: ['**/header-stay.spec.ts', ...(HALF === '2' ? FIRST_HALF : [])],
			use: { ...devices['Desktop Chrome'] }
		},
		// Half 2 holds `header-stay`; half 1 has no such project.
		...(HALF === '1'
			? []
			: [{ name: 'menu', testMatch: '**/header-stay.spec.ts', dependencies: ['chromium'], use: { ...devices['Desktop Chrome'] } }])
	],
	webServer: [
		...ids.map((id) => ({
			command: `node e2e-site/serve.mjs ${id}`,
			url: `http://127.0.0.1:${(brands as Record<string, { port: number }>)[id].port}/`,
			reuseExistingServer: false,
			timeout: 60_000
		})),
		...Object.entries(MEMBER_PORTS).map(([id, port]) => ({
			command: `node e2e-site/serve.mjs ${id} member`,
			url: `http://127.0.0.1:${port}/`,
			reuseExistingServer: false,
			timeout: 60_000
		})),
		{
			command: 'node e2e-site/serve.mjs karbaft sample',
			url: `http://127.0.0.1:${SAMPLE_PORT}/`,
			reuseExistingServer: false,
			timeout: 60_000
		},
		...Object.entries(PROOF_PORTS).map(([name, port]) => ({
			command: `node e2e-site/serve-proof.mjs ${name} ${port}`,
			url: `http://127.0.0.1:${port}/`,
			reuseExistingServer: false,
			timeout: 60_000
		})),
		{
			command: `node e2e-site/serve-proof.mjs dental ${BANDS_PORT}`,
			url: `http://127.0.0.1:${BANDS_PORT}/`,
			reuseExistingServer: false,
			timeout: 60_000
		},
		{
			command: `node e2e-site/serve-shop.mjs ${SHOP_PORT}`,
			url: `http://127.0.0.1:${SHOP_PORT}/`,
			reuseExistingServer: false,
			timeout: 60_000
		}
	]
});
