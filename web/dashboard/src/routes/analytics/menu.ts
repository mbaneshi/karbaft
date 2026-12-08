import type { MenuDecl } from '$lib/menu';
import { ANALYTICS } from '$lib/messages/analytics';

export const menu: MenuDecl = { label: ANALYTICS.nav, href: '/analytics', icon: 'chart', order: 40 };
