import type { MenuDecl } from '$lib/menu';
import { OUTBOX } from '$lib/messages/outbox';

export const menu: MenuDecl = { label: OUTBOX.nav, href: '/outbox', icon: 'outbox', order: 50, permission: 'outbox:retry', section: 'system' };
