import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// The browser bar and the splash screen are painted before any token is read,
// so `app.html` and the manifest repeat the page colour.
const read = (path: string) => readFileSync(path, 'utf8'); // from web/dashboard
const pages = [...read('src/lib/tokens/tokens.css').matchAll(/--color-surface-page: (#[0-9a-f]{6});/g)].map((m) => m[1]);

describe('the colour painted before the tokens', () => {
	it('is the page surface in app.html, light and dark', () => {
		const html = read('src/app.html');
		for (const [hex, scheme] of [
			[pages[0], 'light'],
			[pages[1], 'dark']
		])
			expect(html).toContain(`content="${hex}" media="(prefers-color-scheme: ${scheme})"`);
	});

	it('is the light page surface on the splash screen', () => {
		expect(JSON.parse(read('static/manifest.webmanifest')).background_color).toBe(pages[0]);
	});
});
