import type { MenuDecl } from '$lib/menu';
import { WALLET } from '$lib/wallet';

export const menu: MenuDecl = { label: WALLET.nav, href: '/wallet', icon: 'wallet', order: 70, permission: 'wallet:read', section: 'money' };
