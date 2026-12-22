import type { MenuDecl } from '$lib/menu';
import { INBOX } from './messages';

export const menu: MenuDecl = { label: INBOX.title, href: '/inbox', icon: 'check-circle', order: 29, section: 'assistant' };
