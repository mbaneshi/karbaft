import type { MenuDecl } from '$lib/menu';
import { TRANSLATIONS } from '$lib/messages/translations';

export const menu: MenuDecl = { label: TRANSLATIONS.nav, href: '/translations', icon: 'chat-text', order: 12, permission: 'translation:write', section: 'site' };
