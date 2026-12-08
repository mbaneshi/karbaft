import type { MenuDecl } from '$lib/menu';

/** One distinct icon per known entity type (#107); any other type gets a folder. */
export const ENTITY_ICONS: Record<string, string> = {
	page: 'file',
	post: 'article',
	faq_item: 'question',
	lead: 'address-book'
};

/** One entry per enabled entity type, in module order. */
export const menu: MenuDecl = ({ entities }) =>
	entities.map((e) => ({ label: e.label_plural, href: `/e/${e.type}`, icon: ENTITY_ICONS[e.type] ?? 'folder', order: 20 }));
