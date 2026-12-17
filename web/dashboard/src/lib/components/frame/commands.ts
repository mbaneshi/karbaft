import type { MenuSection } from '$lib/menu';

export interface Command {
	label: string;
	href: string;
	section: string;
}

export const buildCommands = (sections: MenuSection[]): Command[] =>
	sections.flatMap((s) => s.items.map((e) => ({ label: e.label, href: e.href, section: s.label })));

/** Arabic keyboards type «ي» and «ك»; the zero-width non-joiner and spaces are often skipped. */
const fold = (s: string) => s.replaceAll('ي', 'ی').replaceAll('ك', 'ک').replace(/[‌\s]/g, '').toLowerCase();

export function matchCommands(all: Command[], query: string): Command[] {
	const q = fold(query);
	return q ? all.filter((c) => fold(c.label).includes(q) || fold(c.section).includes(q)) : all;
}
