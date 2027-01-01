/**
 * Every page of the dashboard is drawn from a document or is named here with its
 * reason. A new page in neither turns this red: give it a document.
 *
 * The list only gets shorter. A page that gets its document, or goes away, turns
 * this red until its line is taken out. A new line is a ruling to ask for, not a
 * way to pass: the first ten are closed (docs/answers.md 036b5e084, with the
 * reasons of docs/answers-g.md 139097c4e); the table of pages says who holds the
 * rest (docs/operations/pages-from-documents.md).
 */
import { describe, expect, it } from 'vitest';

const ROUTES = import.meta.glob('../../routes/**/*.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

const BY_HAND: Record<string, string> = {
	// Stay by hand.
	'/account': 'password, phone code, devices, chat code: as `/login`, no place for a document to put together',
	'/agent': 'a conversation, with proposals beside it',
	'/e/[type]': 'one frame for every record type: a new type needs no new page',
	'/e/[type]/[id]': 'the same frame; for a page it is also the editor, with talk and preview',
	'/guide/[id]': 'a few lines around one lesson, and the lesson is data already',
	'/inbox': 'its title holds a number no document can say; each card is a decision with its own preview',
	'/shop/orders/[id]': 'which button stands there follows from the order’s state and money: the shop’s rules, not words',
	'/studio/[id]': 'a page editor',
	'/login': 'before sign-in: no read and no right to ask by',
	'/setup': 'before sign-in: no read and no right to ask by',
	'/dev-kit': 'shows the pieces themselves, to developers',
	'/dev-kit/catalog': 'shows the pieces themselves, to developers',
	'/dev-kit/catalog/[id]': 'shows the pieces themselves, to developers',
	// Until something named arrives.
	'/channels': 'a list of talks and one open beside it; until receiving messages arrives',
	'/': 'the home; until a person can arrange it',
	'/overview': 'the same screen as the site’s home; until the home can be arranged',
	'/settings/[group]': 'until its document is written',
	'/shop/settings': 'until its document is written (pinned by its tests)',
	'/charges/unit/[id]': 'until the whole page is in its document'
};

/** A page's own source, and that of the components it imports from its own folder. */
function source(file: string): string {
	const dir = file.slice(0, file.lastIndexOf('/'));
	const own = [...ROUTES[file].matchAll(/from '\.\/([A-Za-z]+\.svelte)'/g)].map((m) => ROUTES[`${dir}/${m[1]}`] ?? '');
	return [ROUTES[file], ...own].join('\n');
}

const address = (file: string): string => file.slice('../../routes'.length, -'/+page.svelte'.length) || '/';
const PAGES = Object.keys(ROUTES).filter((f) => f.endsWith('/+page.svelte'));
const drawn = (file: string): boolean => /SCREENS\[|\sscreen="/.test(source(file));

describe('a page of the dashboard is drawn from a document, or named with its reason', () => {
	it('finds the pages and tells the two apart', () => {
		expect(PAGES.map(address)).toContain('/control');
		expect(PAGES.filter(drawn).map(address)).toContain('/control');
	});

	it('no page is in neither: give a new page a document', () => {
		expect(PAGES.filter((f) => !drawn(f) && !(address(f) in BY_HAND)).map(address)).toEqual([]);
	});

	it('the list only gets shorter: a page with its document, or gone, leaves it', () => {
		const undrawn = new Set(PAGES.filter((f) => !drawn(f)).map(address));
		expect(Object.keys(BY_HAND).filter((name) => !undrawn.has(name))).toEqual([]);
	});
});
