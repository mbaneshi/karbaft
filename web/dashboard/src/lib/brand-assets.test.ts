import { describe, expect, it } from 'vitest';

// Brand v1.0 assets (brand/karbaft/build.py): text is outlined, nothing is
// fetched from anywhere, and the colours are the approved palette only.
const svgs = import.meta.glob<string>(['../../../../brand/karbaft/*.svg', '../../static/favicon.svg'], {
	query: '?raw',
	import: 'default',
	eager: true
});
const pngs = import.meta.glob<string>(['../../../../brand/karbaft/*.png', '../../static/icons/*.png'], {
	query: '?inline',
	import: 'default',
	eager: true
});

const PALETTE = new Set(['#006b70', '#38c8be', '#f2b84b', '#159a80', '#11262d', '#fff8ed']);
const name = (path: string) => path.split('/').pop() ?? path;

/** Width and height from a PNG's IHDR chunk, given an inline data URL. */
function pngSize(dataUrl: string): [number, number] {
	const bytes = Uint8Array.from(atob(dataUrl.split(',')[1]), (c) => c.charCodeAt(0));
	const view = new DataView(bytes.buffer);
	expect([...bytes.slice(1, 4)].map((b) => String.fromCharCode(b)).join('')).toBe('PNG');
	return [view.getUint32(16), view.getUint32(20)];
}

describe('brand assets', () => {
	it('has the whole logo set', () => {
		const names = Object.keys(svgs).map(name).sort();
		expect(names).toEqual([
			'app-icon.svg',
			'favicon.svg',
			'lockup-dark.svg',
			'lockup-light.svg',
			'symbol-dark.svg',
			'symbol-light.svg',
			'symbol-mono.svg'
		]);
	});

	it('no svg contains a <text element or font-family', () => {
		for (const [path, svg] of Object.entries(svgs)) {
			expect(svg, name(path)).not.toMatch(/<text\b/);
			expect(svg, name(path)).not.toMatch(/font-family|@font-face|@import/);
		}
	});

	it('no svg references an external url (other than the xmlns)', () => {
		for (const [path, svg] of Object.entries(svgs)) {
			const urls = svg.match(/https?:\/\/[^\s"')]+/g) ?? [];
			expect(urls, name(path)).toEqual(['http://www.w3.org/2000/svg']);
			expect(svg, name(path)).not.toMatch(/href=|url\(/);
		}
	});

	it('symbol palette uses only approved hex values', () => {
		for (const [path, svg] of Object.entries(svgs)) {
			for (const hex of svg.match(/#[0-9a-fA-F]{6}\b/g) ?? []) {
				expect(PALETTE.has(hex.toLowerCase()), `${name(path)}: ${hex}`).toBe(true);
			}
		}
	});

	it('avatar is 512x512', () => {
		const avatar = Object.entries(pngs).find(([p]) => name(p) === 'avatar-512.png');
		expect(avatar).toBeDefined();
		expect(pngSize(avatar![1])).toEqual([512, 512]);
	});
});

const manifestFiles = import.meta.glob<string>('../../static/manifest.webmanifest', {
	query: '?raw',
	import: 'default',
	eager: true
});
const statics = Object.keys(import.meta.glob('../../static/**/*.{png,svg}'));
const appHtml = import.meta.glob<string>('../app.html', { query: '?raw', import: 'default', eager: true });

describe('web manifest', () => {
	it('manifest has start_url and scope /admin/ and every icon path exists', () => {
		const raw = Object.values(manifestFiles)[0];
		expect(raw).toBeDefined();
		const m = JSON.parse(raw);
		expect(m.start_url).toBe('/admin/');
		expect(m.scope).toBe('/admin/');
		expect(m.lang).toBe('fa');
		expect(m.dir).toBe('rtl');
		expect(m.name).toBe('کاربافت');
		expect(m.icons.length).toBeGreaterThan(0);
		for (const icon of m.icons) {
			expect(icon.src.startsWith('/admin/')).toBe(true);
			expect(statics).toContain(`../../static/${icon.src.slice('/admin/'.length)}`);
		}
	});

	it('the shell links the favicon and manifest through the asset path', () => {
		const html = Object.values(appHtml)[0];
		expect(html).toContain('href="%sveltekit.assets%/favicon.svg"');
		expect(html).toContain('href="%sveltekit.assets%/manifest.webmanifest"');
		expect(html).not.toContain('href="data:,"');
	});
});
