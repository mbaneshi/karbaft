import { afterEach, describe, expect, it, vi } from 'vitest';
import SAME from './messages/fixtures/crm-same-words.json';
import SHARED_EN from './messages/en/server-names.json';
import SHARED_PT from './messages/pt/server-names.json';
import CRM_EN from '../routes/crm/names/en.json';
import CRM_PT from '../routes/crm/names/pt.json';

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
 * crm's guides, its sentence on the modules screen, its name on the usage screen, its inbox source and its
 * server names moved from the shared files into routes/crm. The file `fixtures/crm-same-words.json`
 * was written from the shared files BEFORE the move, in the three languages: every word is the same
 * after it (the idea of session 6's wording_same_words for booking).
 */
describe('crm\'s texts are word for word what they were in the shared files', () => {
	for (const lang of ['fa', 'en', 'pt'] as const) {
		it(`${lang}: guides, about, feature, inbox source`, async () => {
			const t = await shared(lang);
			for (const [path, guide] of Object.entries(SAME.guides[lang])) expect(t.GUIDES[path], path).toEqual(guide);
			expect(t.MODULES.about.crm).toBe(SAME.about[lang]);
			expect(t.USAGE.features.crm).toBe(SAME.feature[lang]);
			expect(t.INBOX.sources.crm_outreach_draft).toBe(SAME.inboxSource[lang]);
		});
	}

	for (const [lang, names] of [['en', CRM_EN], ['pt', CRM_PT]] as const) {
		it(`${lang}: the dashboard still translates what the crm crate sends, from the module's own file`, async () => {
			localStorage.setItem('karb.dashboard.lang', lang);
			vi.resetModules();
			const { named } = await import('$lib/serverNames');
			const sample = Object.keys(names).slice(0, 5);
			const served = await named('/v1/modules', sample.map((label) => ({ label })), async () => ({ language: 'fa' }));
			expect(served.map((x) => x.label)).toEqual(sample.map((k) => names[k as keyof typeof names]));
		});
	}

	it('the 137 server names are the same words, and no longer in the shared files', () => {
		expect(Object.keys(SAME.names.en)).toHaveLength(137);
		expect(CRM_EN).toEqual(SAME.names.en);
		expect(CRM_PT).toEqual(SAME.names.pt);
		for (const key of Object.keys(SAME.names.en)) {
			expect(key in SHARED_EN, `${key} still in the shared English names`).toBe(false);
			expect(key in SHARED_PT, `${key} still in the shared Portuguese names`).toBe(false);
		}
	});
});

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
