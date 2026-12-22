import { allowed, type MenuContext, type MenuEntry } from '$lib/menu';
import { HOME } from '$lib/messages/home';
import { HOME_PERMISSION, OPERATOR_HOME_FIRST } from '../control/gate';

/**
 * «وضعیت همین سایت» (#804): the site overview's entry for the person whose
 * home address draws the operator home, so only on the control room, for a
 * holder of `fleet:read`, while the operator home is the first screen. On
 * every other site «خانه» is the site overview and this entry is not there.
 */
export const menu = (ctx: MenuContext, first: boolean = OPERATOR_HOME_FIRST): MenuEntry[] =>
	ctx.controlRoom === true && first && allowed(ctx.perms, HOME_PERMISSION)
		? [{ label: HOME.siteStatus, href: '/overview', icon: 'globe', order: 48, permission: HOME_PERMISSION, section: 'system' }]
		: [];
