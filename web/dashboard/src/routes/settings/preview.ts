import type { DerivedTheme } from '$lib/api/settings';

/** A token name as a CSS custom property: `color.text.brand` → `--color-text-brand` (Rust `css_name`). */
export const cssName = (token: string) => `--${token.replaceAll('.', '-')}`;

/**
 * The inline style that scopes one mode's derived tokens to an element:
 * the mode's colours and the shared statics (radius, space, font, motion),
 * exactly as the server returned them; nothing is computed here.
 */
export function themeVars(d: Pick<DerivedTheme, 'modes' | 'statics'>, mode: 'light' | 'dark'): string {
	const decls = [`color-scheme: ${mode}`];
	for (const [k, v] of Object.entries(d.statics)) decls.push(`${cssName(k)}: ${v}`);
	for (const [k, v] of Object.entries(d.modes[mode])) decls.push(`${cssName(k)}: ${v}`);
	return decls.join('; ');
}

/** Field name → its Persian label (`x-label`). */
export const labelsOf = (props: Record<string, { 'x-label'?: string }> | undefined): Record<string, string> =>
	Object.fromEntries(Object.entries(props ?? {}).map(([k, f]) => [k, f['x-label'] ?? '']));

/**
 * The preview frame's document: the server's page HTML with the colour
 * mode forced on `<html>` (the derived CSS honours `data-color-mode`) and
 * every link aimed at a new tab, which the sandbox (no `allow-popups`)
 * refuses: the preview cannot navigate away or count a visit. The page's
 * own scripts are taken out: the sandbox would refuse them anyway (and say
 * so in the console), and the mode is already forced here.
 */
export function frameDoc(html: string, mode: 'light' | 'dark'): string {
	const bare = html.replace(/<script\b[\s\S]*?<\/script>/gi, '');
	// A site that pins its mode (`theme.mode`) already carries it: the preview shows what visitors see.
	const pinned = /<html\b[^>]*\sdata-color-mode=/i.test(bare);
	const withMode = pinned ? bare : bare.replace(/<html\b/i, `<html data-color-mode="${mode}"`);
	const at = withMode.search(/<head[^>]*>/i);
	if (at < 0) return `<base target="_blank">${withMode}`;
	const end = withMode.indexOf('>', at) + 1;
	return `${withMode.slice(0, end)}<base target="_blank">${withMode.slice(end)}`;
}
