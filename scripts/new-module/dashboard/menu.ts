import type { MenuDecl, MenuEntry } from '$lib/menu';
import { TOYBOX } from './messages';

export const menu: MenuDecl = ({ entities }): MenuEntry[] =>
	entities.some((e) => e.type === 'toy_note')
		? [{ label: TOYBOX.title, href: '/toybox', icon: 'question', order: 26, permission: 'toy_note:read', section: 'audience' }]
		: [];
