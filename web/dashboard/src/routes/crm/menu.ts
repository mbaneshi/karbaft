import type { MenuDecl, MenuEntry } from '$lib/menu';
import { CRM } from './messages';

/**
 * The pipeline, next to the CRM's entity lists (order 21: right after entities),
 * and the outreach approval queue right after it (order 22).
 */
export const menu: MenuDecl = ({ entities }): MenuEntry[] => [
	...(entities.some((e) => e.type === 'crm_opportunity')
		? [{ label: CRM.pipeline, href: '/crm', icon: 'columns', order: 21, section: 'audience' as const }]
		: []),
	...(entities.some((e) => e.type === 'crm_outreach_draft')
		? [{ label: CRM.queue, href: '/crm/queue', icon: 'list-checks', order: 22, section: 'audience' as const }]
		: []),
	...(entities.some((e) => e.type === 'crm_opportunity')
		? [{ label: CRM.noticeMenu, href: '/crm/notice', icon: 'list-checks', order: 23, section: 'audience' as const }]
		: [])
];
