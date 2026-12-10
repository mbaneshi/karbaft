import type { MenuDecl } from '$lib/menu';
import { FILES } from '$lib/messages/files';

export const menu: MenuDecl = {
	label: FILES.nav,
	href: '/files',
	icon: 'folder',
	order: 52,
	permission: 'storage:read',
	section: 'content'
};
