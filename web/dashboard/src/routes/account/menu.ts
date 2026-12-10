import type { MenuDecl } from '$lib/menu';
import { ACCOUNT } from '$lib/messages/account';

export const menu: MenuDecl = { label: ACCOUNT.nav, href: '/account', icon: 'user', order: 80, section: 'system' };
