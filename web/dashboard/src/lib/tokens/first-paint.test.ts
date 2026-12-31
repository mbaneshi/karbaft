import { describe, expect, it } from 'vitest';
import html from '../../app.html?raw';
import manifest from '../../../static/manifest.webmanifest?raw';
import { outputs } from '../../../scripts/tokens.mjs';

// The browser bar and the splash screen are painted before any token is read,
// so `app.html` and the manifest repeat the page colour.
const tokens = outputs()['web/dashboard/src/lib/tokens/tokens.css'];
const pages = [...tokens.matchAll(/--color-surface-page: (#[0-9a-f]{6});/g)].map((m) => m[1]);

describe('the colour painted before the tokens', () => {
	it('is the page surface in app.html, light and dark', () => {
		for (const [hex, scheme] of [
			[pages[0], 'light'],
			[pages[1], 'dark']
		])
			expect(html).toContain(`content="${hex}" media="(prefers-color-scheme: ${scheme})"`);
	});

	it('is the light page surface on the splash screen', () => {
		expect(JSON.parse(manifest).background_color).toBe(pages[0]);
	});
});
