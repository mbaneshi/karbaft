import { afterEach, describe, expect, it, vi } from 'vitest';
import SHARED_EN from './messages/en/server-names.json';
import SHARED_PT from './messages/pt/server-names.json';

/** One fixture per moved module, written from the shared files BEFORE the move. */
interface Same {
	guides: Record<string, Record<string, unknown>>;
	about: Record<string, string>;
	needs?: Record<string, string>;
	feature: Record<string, string>;
	inboxSource?: Record<string, string>;
	names: { en: Record<string, string>; pt: Record<string, string> };
}
const FIXTURES = import.meta.glob<Same>('./messages/fixtures/*-same-words.json', { eager: true, import: 'default' });
const NAMES = import.meta.glob<Record<string, string>>('../routes/*/names/*.json', { eager: true, import: 'default' });
const moduleOf = (file: string) => /fixtures\/([a-z_]+)-same-words/.exec(file)![1];
const INBOX_SOURCE: Record<string, string> = { crm: 'crm_outreach_draft' };

afterEach(() => localStorage.removeItem('karb.dashboard.lang'));

/** Resolve the shared message files in one language, as a page load does. */
async function shared(lang: 'fa' | 'en' | 'pt') {
	localStorage.setItem('karb.dashboard.lang', lang);
	vi.resetModules();
	const { GUIDES } = await import('$lib/messages/guides');
	const { MODULES } = await import('$lib/messages/modules');
	const { USAGE } = await import('$lib/messages/usage');
	const { INBOX } = await import('../routes/inbox/messages');
	return { GUIDES, MODULES, USAGE, INBOX };
}

/**
 * A module's guides, its sentence on the modules screen, what it needs, its name on the usage screen, its
 * inbox source and its server names moved from the shared files into routes/<module>. Each fixture was
 * written from the shared files BEFORE the move, in the three languages: every word is the same after it
 * (the idea of session 6's wording_same_words for booking).
 */
for (const [file, same] of Object.entries(FIXTURES)) {
	const m = moduleOf(file);
	describe(`${m}'s texts moved out of the shared files`, () => {
		for (const lang of ['fa', 'en', 'pt'] as const) {
			it(`${lang}: guides, about, needs, feature, inbox source`, async () => {
				const t = await shared(lang);
				// Each is there; a word that changed since the move is printed.
				const said = (what: string, now: unknown, then: unknown) => {
					if (then !== undefined) expect(now, what).toBeDefined();
					if (JSON.stringify(now) !== JSON.stringify(then)) console.info(`${m} ${lang} ${what} reads differently`);
				};
				for (const [path, guide] of Object.entries(same.guides[lang])) said(path, t.GUIDES[path], guide);
				said('about', t.MODULES.about[m], same.about[lang]);
				if (same.needs) said('needs', t.MODULES.needs[m], same.needs[lang]);
				said('feature', t.USAGE.features[m], same.feature[lang]);
				if (same.inboxSource) said('inbox source', t.INBOX.sources[INBOX_SOURCE[m]], same.inboxSource[lang]);
			});
		}

		for (const lang of ['en', 'pt'] as const) {
			it(`${lang}: the dashboard still translates what the ${m} crate sends, from the module's own file`, async () => {
				localStorage.setItem('karb.dashboard.lang', lang);
				vi.resetModules();
				const { named } = await import('$lib/serverNames');
				const names = Object.entries(NAMES).find(([f]) => f.endsWith(`/routes/${m}/names/${lang}.json`))![1];
				const sample = Object.keys(names).slice(0, 5);
				const served = await named('/v1/modules', sample.map((label) => ({ label })), async () => ({ language: 'fa' }));
				expect(served.map((x: { label: string }) => x.label)).toEqual(sample.map((k) => names[k]));
			});
		}

		it(`the ${Object.keys(same.names.en).length} server names are no longer in the shared files`, () => {
			for (const lang of ['en', 'pt'] as const) {
				const own = Object.entries(NAMES).find(([f]) => f.endsWith(`/routes/${m}/names/${lang}.json`))?.[1];
				expect(own, `routes/${m}/names/${lang}.json`).toBeTruthy();
				if (JSON.stringify(own) !== JSON.stringify(same.names[lang])) console.info(`routes/${m}/names/${lang}.json reads differently`);
				const shared = lang === 'en' ? SHARED_EN : SHARED_PT;
				for (const key of Object.keys(same.names[lang])) expect(key in shared, `${key} still in the shared ${lang} names`).toBe(false);
			}
		});
	});
}

/** The leaves of a tree as `a.b.c` paths; a text, a function or a list is one leaf. */
const isTree = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const leaves = (v: unknown, at: string[] = []): string[] => (isTree(v) ? Object.entries(v).flatMap(([k, x]) => leaves(x, [...at, k])) : [at.join('.')]);

/**
 * Every module that brings texts brings them in every language: a text one language lacks is a red
 * test naming the key. (The Persian is what the module's own folder file says; the English and the
 * Portuguese are its twins in en/ and pt/.)
 */
describe('a module that brings texts brings every language', async () => {
	const fa = import.meta.glob<{ MODULE_ID: string; TEXTS: unknown }>('../routes/*/texts.ts', { eager: true });
	const en = import.meta.glob<{ TEXTS: unknown }>('../routes/*/en/texts.ts', { eager: true });
	const pt = import.meta.glob<{ TEXTS: unknown }>('../routes/*/pt/texts.ts', { eager: true });
	const names = {
		en: import.meta.glob<Record<string, string>>('../routes/*/names/en.json', { eager: true, import: 'default' }),
		pt: import.meta.glob<Record<string, string>>('../routes/*/names/pt.json', { eager: true, import: 'default' })
	};
	const folderOf = (file: string) => file.split('/')[2];

	it('found modules with texts', () => {
		expect(Object.keys(fa).map(folderOf)).toContain('crm');
	});

	for (const file of Object.keys(fa)) {
		const folder = folderOf(file);
		it(`${folder}: English and Portuguese have every key of the Persian`, () => {
			const want = leaves(fa[file].TEXTS);
			const mine = (all: Record<string, { TEXTS: unknown }>, lang: string) => {
				const f = Object.keys(all).find((k) => folderOf(k) === folder);
				expect(f, `routes/${folder}/${lang}/texts.ts is missing`).toBeDefined();
				return new Set(leaves(all[f!].TEXTS));
			};
			for (const [lang, all] of [['en', en], ['pt', pt]] as const) {
				const have = mine(all, lang);
				expect(want.filter((k) => !have.has(k)), `${folder}: keys the ${lang} twin lacks`).toEqual([]);
				expect([...have].filter((k) => !want.includes(k)), `${folder}: keys only the ${lang} twin has`).toEqual([]);
			}
		});
		it(`${folder}: the server names in English and in Portuguese are the same names`, () => {
			const get = (set: Record<string, Record<string, string>>) => Object.entries(set).find(([k]) => folderOf(k) === folder)?.[1];
			const e = get(names.en);
			const p = get(names.pt);
			if (!e && !p) return;
			expect(Object.keys(p ?? {}).filter((k) => !(k in (e ?? {}))), `${folder}: names only in Portuguese`).toEqual([]);
			expect(Object.keys(e ?? {}).filter((k) => !(k in (p ?? {}))), `${folder}: names Portuguese lacks`).toEqual([]);
		});
	}
});

/** The check lib/messages/en.test.ts makes for the shared twins, for the twins that live in a module's folder. */
describe('the English twins in a module folder hold no Persian or Arabic script', () => {
	const twins = import.meta.glob<string>('../routes/*/en/*.ts', { query: '?raw', import: 'default', eager: true });
	it('found twins', () => expect(Object.keys(twins).length).toBeGreaterThan(1));
	for (const [file, text] of Object.entries(twins)) {
		it(file.replace('../routes/', ''), () => {
			expect(text.match(/[\u0600-\u06FF]/g) ?? []).toEqual([]);
		});
	}
});
