import type { MenuDecl } from '$lib/menu';
import { CRM } from './messages';

/** The pipeline, next to the CRM's entity lists (order 21: right after entities). */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'crm_opportunity')
		? [{ label: CRM.pipeline, href: '/crm', icon: 'columns', order: 21, section: 'audience' }]
		: [];
