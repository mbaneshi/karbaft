import type { MenuDecl } from '$lib/menu';
import { APPT } from './messages';

/** The day view, in «مخاطبان» next to the CRM (order 22); only when the module's `booking` entity is on. */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'booking')
		? [{ label: APPT.title, href: '/appointments', icon: 'calendar', order: 22, section: 'audience' }]
		: [];
