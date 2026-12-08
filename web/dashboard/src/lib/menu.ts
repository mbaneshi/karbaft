/**
 * The dashboard menu registry (W0 seam). Each route folder that belongs in
 * the menu holds a `menu.ts` exporting `menu`: one static entry, or a
 * function of what the signed-in user can see (settings groups, entity
 * types). The shell (`routes/+layout.svelte`) builds the menu from every
 * such file, so **adding a screen never edits the layout**:
 *
 * ```ts
 * // routes/reports/menu.ts
 * import type { MenuDecl } from '$lib/menu';
 * export const menu: MenuDecl = { label: 'گزارش‌ها', href: '/reports', icon: 'chart', order: 45 };
 * ```
 */
import type { EntityInfo, Group } from '$lib/types';

export interface MenuEntry {
	label: string;
	/** Path under the dashboard base, e.g. `/agent`. */
	href: string;
	/**
	 * Lower comes first; ties keep declaration order. Taken: settings 10,
	 * entities 20, agent 30, bazdid 40, outbox 50, usage 60, wallet 70,
	 * account 80. Leave gaps; pick a free number.
	 */
	order: number;
	/** An icon name from `design/icons/icons.json`; distinct per entry. */
	icon?: string;
	/** Hidden unless the user holds it (`*:*` and `group:*` grants count). */
	permission?: string;
}

/** What a dynamic entry may depend on. */
export interface MenuContext {
	groups: Group[];
	entities: EntityInfo[];
	perms: string[];
}

export type MenuDecl = MenuEntry | ((ctx: MenuContext) => MenuEntry[]);

/** The same grant rule as the server's `RolePolicy`: exact, `group:*` or `*:*`. */
export function allowed(perms: string[], permission?: string): boolean {
	if (!permission) return true;
	const group = permission.split(':')[0];
	return perms.some((p) => p === '*:*' || p === permission || p === `${group}:*`);
}

/** Every route's declaration, keyed by its file path. */
export const routeMenus: Record<string, MenuDecl> = import.meta.glob<MenuDecl>('../routes/**/menu.ts', {
	eager: true,
	import: 'menu'
});

/** The visible entries, in menu order. */
export function buildMenu(decls: Record<string, MenuDecl>, ctx: MenuContext): MenuEntry[] {
	return Object.values(decls)
		.flatMap((d) => (typeof d === 'function' ? d(ctx) : [d]))
		.filter((e) => allowed(ctx.perms, e.permission))
		.map((e, i) => ({ e, i }))
		.sort((a, b) => a.e.order - b.e.order || a.i - b.i)
		.map(({ e }) => e);
}

/** True when `pathname` (without the base) is the entry's page or below it. */
export function isCurrent(entry: MenuEntry, pathname: string): boolean {
	return pathname === entry.href || pathname.startsWith(`${entry.href}/`);
}
