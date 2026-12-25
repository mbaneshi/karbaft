import type { MenuDecl } from '$lib/menu';
import { APPT, CLOSED } from './messages';

/**
 * The «نوبت‌دهی» section (#366): the day view first (order 22, before the
 * booking entities' 23–26), and the booking switches in its «تنظیمات
 * پیشرفته» fold. Only when the module's `booking` entity is on.
 */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'booking')
		? [
				{ label: APPT.title, href: '/appointments', icon: 'calendar', order: 22, permission: 'booking:read', section: 'booking' },
				{ label: CLOSED.title, href: '/appointments/closed', icon: 'calendar', order: 22.5, permission: 'availability_override:write', section: 'booking' },
				{ label: APPT.settings, href: '/appointments/settings', icon: 'settings', order: 27, permission: 'booking_settings:write', section: 'booking', advanced: true }
			]
		: [];
