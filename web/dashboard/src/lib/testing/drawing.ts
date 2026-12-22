/**
 * Test helpers for comparing two drawings of one screen (UI primitives
 * stage 6b-2): the route's own markup and the same content drawn from its
 * screen document must give the same nodes.
 */
import { tick } from 'svelte';

/** Lets loaders and promises settle. */
export async function settle() {
	for (let i = 0; i < 5; i++) {
		await new Promise((r) => setTimeout(r, 10));
		await tick();
	}
}

/** Attributes that name another element by id, as a whole value or a list of ids. */
const REFERENCES = new Set(['id', 'for', 'form', 'list', 'headers', 'href', 'xlink:href']);

/** `c12`, `c12-title`, `#c12-title` or `url(#c12-clip)`: an id `$props.id()` made, or a reference to one. */
const GENERATED = /^(#|url\(#)?c(\d+)(|[-)].*)$/;

/**
 * The element's markup for comparison. Works on a copy: every comment node
 * (Svelte's block markers) is removed as a node, and the ids `$props.id()`
 * makes (`c<number>`, a count over the whole test run) are numbered in order
 * of first appearance inside that copy, one attribute value at a time. No
 * pattern ever runs over serialized markup.
 */
export function drawing(el: Element): string {
	const copy = el.cloneNode(true) as Element;
	const comments: Node[] = [];
	const walker = document.createTreeWalker(copy, NodeFilter.SHOW_COMMENT);
	while (walker.nextNode()) comments.push(walker.currentNode);
	for (const c of comments) c.parentNode?.removeChild(c);

	const seen = new Map<string, number>();
	const renumber = (token: string): string => {
		const m = GENERATED.exec(token);
		if (!m) return token;
		if (!seen.has(m[2])) seen.set(m[2], seen.size + 1);
		return `${m[1] ?? ''}id${seen.get(m[2])}${m[3]}`;
	};
	for (const node of [copy, ...copy.querySelectorAll('*')]) {
		for (const attr of [...node.attributes]) {
			const refers = REFERENCES.has(attr.name) || attr.name.startsWith('aria-') || attr.value.includes('url(#');
			if (!refers) continue;
			const next = attr.value
				.split(' ')
				.map((token) => renumber(token))
				.join(' ');
			if (next !== attr.value) node.setAttribute(attr.name, next);
		}
	}
	return copy.outerHTML;
}
