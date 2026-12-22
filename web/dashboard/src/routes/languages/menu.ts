import type { MenuDecl } from '$lib/menu';
import { LANGUAGES } from '$lib/messages/languages';

/** The site's extra languages; just before «ترجمه‌ها», which needs one switched on. */
export const menu: MenuDecl = { label: LANGUAGES.nav, href: '/languages', icon: 'chat', order: 11, permission: 'settings:write', section: 'site' };
