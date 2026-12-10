import type { MenuDecl } from '$lib/menu';
import { PERM_READ } from '$lib/api/endUsers';
import { END_USERS } from '$lib/messages/end-users';

export const menu: MenuDecl = { label: END_USERS.nav, href: '/end-users', icon: 'users', order: 57, permission: PERM_READ, section: 'audience' };
