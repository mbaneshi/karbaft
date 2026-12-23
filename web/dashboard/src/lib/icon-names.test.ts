// @vitest-environment node
import { describe, expect, it } from 'vitest';
import { ICONS } from './components/icons';

// A record type names its menu icon as a string. A name the shared set does
// not have, or has only filled, draws nothing and nothing else says so.
// `"x-icon" = "name"` in a schemars attribute, `"x-icon", json!("name")` in code.
const IN_RUST = /"x-icon"\s*(?:=|,\s*json!\()\s*"([^"]*)"/g;
const IN_TOML = /^\s*icon\s*=\s*"([^"]*)"/gm;

// Vite reads the files: the same way other tests reach outside the dashboard.
const sources = import.meta.glob<string>(
	['../../../../crates/core/src/**/*.rs', '../../../../crates/modules/*/src/**/*.rs'],
	{ query: '?raw', import: 'default', eager: true }
);
const manifests = import.meta.glob<string>('../../../../crates/modules/*/module.toml', {
	query: '?raw',
	import: 'default',
	eager: true
});

function read(found: Record<string, string>, pattern: RegExp) {
	return Object.entries(found).flatMap(([path, text]) =>
		[...text.matchAll(pattern)].map((m) => ({ file: path.replace(/^(\.\.\/)+/, ''), name: m[1] }))
	);
}

describe('the icons record types name', () => {
	const all = [...read(sources, IN_RUST), ...read(manifests, IN_TOML)];

	it('are found in the sources', () => {
		expect(all.length).toBeGreaterThan(20);
	});

	it('are all in the set, in the weight the menu draws', () => {
		const missing = all
			.filter(({ name }) => !ICONS[name]?.weights.includes('regular'))
			.map(({ file, name }) => `${file}: ${name}`);
		expect(missing).toEqual([]);
	});
});
