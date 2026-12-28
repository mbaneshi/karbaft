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
 * export const menu: MenuDecl = { label: 'گزارش‌ها', href: '/reports', icon: 'chart', order: 45, section: 'audience' };
 * ```
 *
 * The menu is shown in a few collapsible sections (`SECTIONS`); an entry
 * names its section, and one that names none goes under «مدیریت». An entry
 * marked `advanced` sits in its section's «تنظیمات پیشرفته» fold.
 */
import { SHELL } from '$lib/messages/shell';
import type { EntityInfo, Group } from '$lib/types';

/** The menu's sections, in display order (polish note 26). */
export const SECTION_IDS = ['home', 'booking', 'shop', 'site', 'content', 'assistant', 'audience', 'money', 'control', 'system'] as const;
export type SectionId = (typeof SECTION_IDS)[number];

export interface MenuSection {
	id: SectionId;
	label: string;
	items: MenuEntry[];
}

export interface MenuEntry {
	label: string;
	/** Path under the dashboard base, e.g. `/agent`. */
	href: string;
	/**
	 * Lower comes first; ties keep declaration order. Taken: guide 5, settings 10,
	 * entities 20, crm 21, shop 31–33 (its own section), inbox 29, agent 30, mcp keys 32, bazdid 40, outbox 50, files 52,
	 * daftar 55, end-users 57, fleet 59, usage 60, fleet requests 61, wallet 70, plans 72,
	 * account 80. Leave gaps; pick a free number.
	 */
	order: number;
	/** An icon name from `design/icons/icons.json`; distinct per entry. */
	icon?: string;
	/** Hidden unless the user holds it (`*:*` and `group:*` grants count). */
	permission?: string;
	/** The menu section it sits in; `system` when left out. */
	section?: SectionId;
	/** Listed under the section's «تنظیمات پیشرفته» fold, after the rest (#366). */
	advanced?: boolean;
	/**
	 * Addresses this screen stands in for: while this entry is visible, the
	 * entries at those addresses leave the menu (a module's own screen in place
	 * of its types' generic lists). The replaced screens stay reachable by address.
	 */
	replaces?: string[];
	/** A number of things waiting on this screen, shown beside its name while it is above zero. */
	count?: MenuCount;
}

/** A menu entry's count of waiting things. `value` is reactive; `load` asks for it again. */
export interface MenuCount {
	load(): void;
	value(): number;
	/** The count in words for a screen reader, with the number already in the reader's digits. */
	label(n: string): string;
}

/** What a dynamic entry may depend on. */
export interface MenuContext {
	groups: Group[];
	entities: EntityInfo[];
	perms: string[];
	/** True on the control room (`/v1/site/info` `control_room`); unknown counts as false. */
	controlRoom?: boolean;
	/** `/v1/site/info` `assistant`; only `false` takes the assistant out of the menu. */
	assistant?: boolean;
	/** Asked only when `assistant` is false: this person has earlier conversations to read. */
	pastChats?: boolean;
	/** `/v1/site/info` `currency`; the rial-only screens show only once it is known to be `IRR`. */
	currency?: string;
	/** The ids of the modules switched on for this site (`/v1/modules`); unknown counts as none. */
	modules?: string[];
	/** Modules the site is not entitled to: they keep a menu entry, with a lock. */
	locked?: { id: string; label: string; ended?: boolean }[];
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

/**
 * Which currencies each route folder's screens can handle: the folder's `menu.ts` says it with
 * `export const currencies = ['IRR']` (the codes of the site's `currency`; the payment providers use
 * the same word). A folder that says nothing handles all. This is the ONE place the dashboard learns
 * it: the menu hides such a screen on another currency, and its address, and everything under it,
 * is closed (`closedHere`).
 */
export const routeCurrencies: Record<string, string[]> = Object.fromEntries(
	Object.entries(import.meta.glob<{ currencies?: string[] }>('../routes/*/menu.ts', { eager: true }))
		.filter((e): e is [string, { currencies: string[] }] => Array.isArray(e[1].currencies))
		.map(([file, m]) => [file.split('/')[2], m.currencies])
);

/** Whether a screen of this route folder can handle the site's currency; an unknown currency is no (never guess). */
const handles = (folder: string | undefined, currency: string | undefined) => {
	const limit = folder ? routeCurrencies[folder] : undefined;
	return !limit || (!!currency && limit.includes(currency));
};

/** A screen opened by address on a site whose currency it cannot handle (known, and not in its list). */
export function closedHere(currency: string | undefined, path: string): boolean {
	return !!currency && !handles(path.split('/')[1], currency);
}

/** The visible entries, in menu order; one entry per address (the first declared wins). */
export function buildMenu(decls: Record<string, MenuDecl>, ctx: MenuContext): MenuEntry[] {
	const seen = new Set<string>();
	const visible = Object.entries(decls)
		.filter(([file]) => handles(file.split('/')[2], ctx.currency))
		.map(([, d]) => d)
		.flatMap((d) => (typeof d === 'function' ? d(ctx) : [d]))
		.filter((e) => allowed(ctx.perms, e.permission));
	const replaced = new Set(visible.flatMap((e) => e.replaces ?? []));
	return visible
		.filter((e) => !replaced.has(e.href))
		.filter((e) => !seen.has(e.href) && !!seen.add(e.href))
		.map((e, i) => ({ e, i }))
		.sort((a, b) => a.e.order - b.e.order || a.i - b.i)
		.map(({ e }) => e);
}

/** The entries grouped into their sections, in section order; empty sections left out. */
export function groupMenu(entries: MenuEntry[]): MenuSection[] {
	return SECTION_IDS.map((id) => ({
		id,
		label: SHELL.sections[id],
		items: entries.filter((e) => (e.section ?? 'system') === id)
	})).filter((s) => s.items.length > 0);
}

/** True when `pathname` (without the base) is the entry's page or below it; home (`/`) only itself. */
export function isCurrent(entry: MenuEntry, pathname: string): boolean {
	if (entry.href === '/') return pathname === '/' || pathname === '';
	return pathname === entry.href || pathname.startsWith(`${entry.href}/`);
}

/**
 * The entry of the page at `pathname`: the deepest one that is current, so
 * `/appointments/settings` is its own entry, not «نوبت‌ها» above it.
 */
export function currentEntry(entries: MenuEntry[], pathname: string): MenuEntry | undefined {
	return entries
		.filter((e) => isCurrent(e, pathname))
		.reduce<MenuEntry | undefined>((best, e) => (best && best.href.length >= e.href.length ? best : e), undefined);
}
