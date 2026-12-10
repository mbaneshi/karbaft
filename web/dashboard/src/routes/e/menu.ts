import type { MenuDecl, SectionId } from '$lib/menu';

/** One distinct icon per known entity type (#107); any other type gets a folder. */
export const ENTITY_ICONS: Record<string, string> = {
	page: 'file',
	post: 'article',
	faq_item: 'question',
	lead: 'address-book',
	crm_business: 'map-pin',
	crm_contact: 'users',
	crm_opportunity: 'chart',
	crm_activity: 'list-checks'
};

/** Menu section per entity type (polish note 26); any other type is content. */
export const ENTITY_SECTIONS: Record<string, SectionId> = {
	lead: 'audience',
	crm_business: 'audience',
	crm_contact: 'audience',
	crm_opportunity: 'audience',
	crm_activity: 'audience'
};

/** One entry per enabled entity type, in module order. */
export const menu: MenuDecl = ({ entities }) =>
	entities.map((e) => ({
		label: e.label_plural,
		href: `/e/${e.type}`,
		icon: ENTITY_ICONS[e.type] ?? 'folder',
		order: 20,
		section: ENTITY_SECTIONS[e.type] ?? 'content'
	}));
