import type { MenuDecl } from '$lib/menu';

/** One entry per enabled entity type, in module order. */
export const menu: MenuDecl = ({ entities }) =>
	entities.map((e) => ({ label: e.label_plural, href: `/e/${e.type}`, icon: 'table', order: 20 }));
