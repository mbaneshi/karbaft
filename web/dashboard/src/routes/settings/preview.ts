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
