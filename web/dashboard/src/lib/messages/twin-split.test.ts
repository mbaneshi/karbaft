import { describe, expect, it } from 'vitest';
import { englishGaps, englishNeeded, readFromRegistry, rewriteTwinImports, twinLeaks, twinOf } from '../../../scripts/vite-locale-twins.mjs';

const SRC = '/w/src';

const chunk = (fileName: string, o: Record<string, unknown> = {}) => ({
	type: 'chunk',
	fileName,
	isEntry: false,
	imports: [] as string[],
	modules: {} as Record<string, unknown>,
	...o
});

describe('a language file stays out of the first page', () => {
	it('names a twin file by its directory', () => {
		expect(twinOf('/w/src/lib/messages/en/guides.ts', SRC)).toEqual({ lang: 'en', key: 'lib/messages/en/guides.ts' });
		expect(twinOf('/w/src/lib/screens/pt/home.json?x', SRC)?.lang).toBe('pt');
		expect(twinOf('/w/src/lib/messages/guides.ts', SRC)).toBeNull();
		expect(twinOf('/other/en/x.ts', SRC)).toBeNull();
	});

	it('finds a twin file in a chunk the entry reaches by a static import', () => {
		const bundle = {
			'entry.js': chunk('entry.js', { isEntry: true, imports: ['shared.js'] }),
			'shared.js': chunk('shared.js', { modules: { '/w/src/lib/messages/en/guides.ts': {} } })
		};
		expect(twinLeaks(bundle, SRC)).toEqual([['shared.js', '/w/src/lib/messages/en/guides.ts']]);
	});

	it('does not follow a dynamic import: a language chunk is reached only that way', () => {
		const bundle = {
			'entry.js': chunk('entry.js', { isEntry: true, imports: [], dynamicImports: ['lang-en.js'] }),
			'lang-en.js': chunk('lang-en.js', { modules: { '/w/src/lib/messages/en/guides.ts': {} } })
		};
		expect(twinLeaks(bundle, SRC)).toEqual([]);
	});
});

describe('a twin import becomes a read from the registry', () => {
	const spec = (type: string, local: string, imported?: string) => ({ type, local: { name: local }, imported: imported ? { name: imported } : undefined });

	it('reads named, default and namespace imports', () => {
		expect(readFromRegistry([spec('ImportSpecifier', 'EN_GUIDES', 'GUIDES')], 'en', 'k')).toBe(`const { GUIDES: EN_GUIDES } = __twin("en", "k");`);
		expect(readFromRegistry([spec('ImportDefaultSpecifier', 'names')], 'pt', 'k')).toBe(`const names = __twin("pt", "k").default;`);
		expect(readFromRegistry([spec('ImportNamespaceSpecifier', 'en')], 'en', 'k')).toBe(`const en = __twin("en", "k");`);
	});

	it('rewrites only the twin imports of a module and adds the registry import', () => {
		const code = `import { a } from './en/x';import { b } from './y';\nuse(a, b);`;
		const ast = {
			body: [
				{ type: 'ImportDeclaration', start: 0, end: 27, source: { value: './en/x' }, specifiers: [spec('ImportSpecifier', 'a', 'a')] },
				{ type: 'ImportDeclaration', start: 27, end: 52, source: { value: './y' }, specifiers: [spec('ImportSpecifier', 'b', 'b')] }
			]
		};
		const out = rewriteTwinImports(code, ast, (s: string) => (s === './en/x' ? { lang: 'en', key: 'k' } : null));
		expect(out ?? '').toContain(`const { a: a } = __twin("en", "k");`);
		expect(out ?? '').toContain(`import { b } from './y';`);
		expect((out ?? '').startsWith(`import { __twin } from 'virtual:karb-twins';`)).toBe(true);
	});
});

describe('English goes to another language only where that language is incomplete', () => {
	const own = new Set(['lib/messages/pt/guides.ts', 'lib/messages/pt/charges.ts']);
	const incomplete = new Set(['lib/messages/charges']);

	it('is not shipped where the language is complete', () => {
		expect(englishNeeded('lib/messages/en/guides.ts', 'pt', own, incomplete)).toBe(false);
	});

	it('is shipped where the language has no file, or an incomplete one', () => {
		expect(englishNeeded('lib/messages/en/fleet.ts', 'pt', own, incomplete)).toBe(true);
		expect(englishNeeded('lib/messages/en/charges.ts', 'pt', own, incomplete)).toBe(true);
	});

	it('is shipped everywhere for a language whose coverage is not known', () => {
		expect(englishNeeded('lib/messages/en/guides.ts', 'es', new Set(['lib/messages/es/guides.ts']), null)).toBe(true);
	});
});

describe('English files that are incomplete carry their Persian words', () => {
	it('names the source files English lacks texts in (from the recorded baseline)', () => {
		const gaps = englishGaps(`${(import.meta as unknown as { dirname: string }).dirname}/../../..`) as Set<string> | null;
		expect(gaps).not.toBeNull();
		expect([...gaps!].every((f) => f.endsWith('.ts'))).toBe(true);
		expect(gaps!.has('lib/messages/sales.ts')).toBe(true);
		expect(gaps!.has('lib/messages/home.ts')).toBe(false);
	});
});
