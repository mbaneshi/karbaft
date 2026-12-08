/**
 * The bidi rule for plain strings (where markup cannot go: a page title, an
 * accessible name, a `<title>`): a Latin identifier wrapped in Unicode
 * LEFT-TO-RIGHT ISOLATE … POP DIRECTIONAL ISOLATE, so `_sqlx_migrations`
 * keeps its underscore first inside Persian text. In markup use `<Ltr>`.
 */
export function ltrText(s: string): string {
	return `⁦${s}⁩`;
}
