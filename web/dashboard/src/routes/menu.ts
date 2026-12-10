import type { MenuDecl } from '$lib/menu';
import { SHELL } from '$lib/messages/shell';

/** The dashboard home (the site overview, #152): first in the menu, on its own above the sections. */
export const menu: MenuDecl = { label: SHELL.home, href: '/', icon: 'squares', order: 0, section: 'home' };
