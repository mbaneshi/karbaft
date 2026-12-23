import { allowed, type MenuContext, type MenuEntry } from '$lib/menu';
import { HOME } from '$lib/messages/home';
import { HOME_PERMISSION, OPERATOR_HOME_FIRST } from './gate';

/**
 * The operator home's own entry (#804): only on the control room, only for a
 * holder of `fleet:read`, and only while the operator home is not the first
 * screen (then «خانه» already leads to it).
 */
export const menu = (ctx: MenuContext, first: boolean = OPERATOR_HOME_FIRST): MenuEntry[] =>
	ctx.controlRoom === true && !first && allowed(ctx.perms, HOME_PERMISSION)
		? [{ label: HOME.nav, href: '/control', icon: 'bell', order: 58, permission: HOME_PERMISSION, section: 'control' }]
		: [];
