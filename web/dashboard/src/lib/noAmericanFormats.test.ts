import { describe, expect, it } from 'vitest';

// Numbers and dates take their locale tag from NUMBER_TAG and DATE_TAG in i18n.ts. A language
// pair such as resolve(LOCALE, 'fa-IR', 'en-US') would give Portuguese American separators.
const sources = import.meta.glob(['/src/**/*.ts', '/src/**/*.svelte', '!/src/**/*.test.ts', '!/src/lib/i18n.ts'], {
	query: '?raw',
	import: 'default',
	eager: true
}) as Record<string, string>;

describe('formats', () => {
	it('never pick the number or date locale by testing the language', () => {
		const bad = /resolve\(LOCALE,\s*'fa-IR',\s*'en-US'\)|LOCALE === 'en' \? 'en-(US|GB)'/;
		const found = Object.entries(sources)
			.filter(([, text]) => bad.test(text))
			.map(([file]) => file);
		expect(found).toEqual([]);
	});

	it('found the sources', () => {
		expect(Object.keys(sources).length).toBeGreaterThan(200);
	});
});
