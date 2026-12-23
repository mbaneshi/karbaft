import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import MANIFEST from '$lib/pack-previews.json';
import PickCards from './PickCards.svelte';
import { previewOf, type Manifest } from './previews';
import { REQUESTS } from '$lib/messages/fleet';

// Node's own modules, taken at run time: the dashboard has no Node types.
const proc = (globalThis as unknown as { process: { cwd(): string; getBuiltinModule(id: string): unknown } }).process;
const { existsSync, readdirSync, readFileSync, statSync } = proc.getBuiltinModule('node:fs') as {
	existsSync(p: string): boolean;
	readdirSync(p: string): string[];
	readFileSync(p: string): Uint8Array;
	statSync(p: string): { size: number };
};
const { createHash } = proc.getBuiltinModule('node:crypto') as {
	createHash(a: 'sha256'): { update(d: string | Uint8Array): void; digest(e: 'hex'): string };
};
const DASHBOARD = proc.cwd();
const PACKS_DIR = `${DASHBOARD}/../../packs`;
const STATIC = `${DASHBOARD}/static`;
const manifest = MANIFEST as Manifest;

/** As `scripts/pack-previews.mjs` counts a pack and its media. */
function packHash(dir: string): string {
	const hash = createHash('sha256');
	const add = (name: string) => {
		hash.update(name + '\0');
		hash.update(readFileSync(`${dir}/${name}`));
	};
	add('pack.json');
	if (existsSync(`${dir}/demo.json`)) add('demo.json');
	if (existsSync(`${dir}/media`)) for (const f of readdirSync(`${dir}/media`).sort()) add(`media/${f}`);
	return hash.digest('hex');
}

const packDirs = new Map(
	readdirSync(PACKS_DIR)
		.map((n) => `${PACKS_DIR}/${n}`)
		.filter((d) => existsSync(`${d}/pack.json`))
		.map((d) => [(JSON.parse(new TextDecoder().decode(readFileSync(`${d}/pack.json`))) as { id: string }).id, d])
);

describe('the pictures on the cards', () => {
	it('are of the packs as they are now', () => {
		for (const [id, entry] of Object.entries(manifest)) {
			const dir = packDirs.get(id);
			expect(dir && packHash(dir), `the pack ${id} changed without its pictures: run scripts/pack-previews.mjs (its head says how)`).toBe(entry.hash);
		}
	});

	it('are all there, and the thumbnails are at most 200 KB in all', () => {
		let bytes = 0;
		for (const [id, entry] of Object.entries(manifest)) {
			for (const look of Object.keys(entry.looks)) {
				const p = previewOf(STATIC, id, look)!;
				bytes += statSync(p.thumb).size;
				expect(statSync(p.large).size).toBeGreaterThan(0);
			}
		}
		expect(bytes).toBeLessThanOrEqual(200 * 1024);
	});

	const sample: Manifest = { dental: { hash: '', looks: { '': { primary: '#0E6E6E', accent: '#E4A11B' } } } };

	it('a pack without a picture is a plain card; one with a picture shows it and its two colours', () => {
		expect(previewOf('/admin', 'salon', '', sample)).toBeUndefined();
		expect(previewOf('/admin', 'dental', 'warm', sample)).toBeUndefined();
		const { container } = render(PickCards, {
			id: 'p',
			legend: 'بسته',
			value: 'dental',
			options: [
				{ value: 'dental', label: 'دندان‌پزشکی', preview: previewOf('/admin', 'dental', '', sample) },
				{ value: 'salon', label: 'سالن زیبایی' }
			]
		});
		expect(screen.getByRole('radio', { name: 'دندان‌پزشکی' })).toBeChecked();
		expect(screen.getByRole('radio', { name: 'سالن زیبایی' })).not.toBeChecked();
		const images = container.querySelectorAll('img');
		expect(images).toHaveLength(1);
		expect(images[0]).toHaveAttribute('src', '/admin/pack-previews/dental-180.webp');
		expect(container).toHaveTextContent('#0E6E6E');
		expect(container.querySelector('a')).toHaveAttribute('href', '/admin/pack-previews/dental-360.webp');
	});

	it('shows the first few, the chosen one among them, and the rest behind «همه را ببینید»', () => {
		const options = ['a', 'b', 'c', 'd', 'e'].map((v) => ({ value: v, label: v }));
		const { container } = render(PickCards, { id: 'p', legend: 'بسته', value: 'e', options, first: 2 });
		const fold = container.querySelector('details')!;
		expect(fold.open).toBe(false);
		expect(fold.querySelector('summary')).toHaveTextContent(REQUESTS.seeAll);
		expect([...fold.querySelectorAll('input')].map((i) => i.value)).toEqual(['b', 'c', 'd']);
		expect(screen.getByRole('radio', { name: 'e' })).toBeChecked();
		// one group across both parts
		expect(new Set([...container.querySelectorAll('input')].map((i) => i.name))).toEqual(new Set(['p']));
	});
});
