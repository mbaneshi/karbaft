/**
 * A page made from the server's `tip@1` template: named slots of words, and
 * the few things the owner may change around them. Positions, sizes, colours
 * and letters are the template's and the site's.
 */

export const TEMPLATE = 'tip@1';
export type Layout = 'cover' | 'body' | 'closing';
export type Ground = 'page' | 'primary' | 'accent';
export const GROUNDS: readonly Ground[] = ['page', 'primary', 'accent'];
/** The drawings of `tip@1`; the first is what a cover shows when none is named. */
export const DRAWINGS = ['message', 'booking', 'waiting', 'tooth', 'checkup'] as const;
/** The slots of each layout, in the order they are filled in. */
export const SLOTS: Record<Layout, readonly string[]> = {
	cover: ['title', 'subtitle', 'source'],
	body: ['title', 'body', 'source'],
	closing: ['title', 'body', 'source']
};

export interface Filled {
	layout: Layout;
	slots: Record<string, string>;
	ground: Ground;
	/** A drawing's name or `none`; read on a cover only. */
	drawing: string;
	/** Read on a body page only. */
	number: boolean;
}

export interface TemplateContent {
	type: 'template';
	template: string;
	slots?: Record<string, string>;
}

export const emptyPage = (): Filled => ({ layout: 'body', slots: {}, ground: 'page', drawing: DRAWINGS[0], number: true });

/** The page an item holds, or `null` when this screen does not know it. */
export function filledOf(content: TemplateContent, props: Record<string, unknown> = {}): Filled | null {
	const [id, layout] = content.template.split('/');
	if (id !== TEMPLATE || !(layout === 'cover' || layout === 'body' || layout === 'closing')) return null;
	return {
		layout,
		slots: { ...content.slots },
		ground: GROUNDS.find((g) => g === props.ground) ?? 'page',
		drawing: typeof props.drawing === 'string' ? props.drawing : DRAWINGS[0],
		number: props.page_number !== false
	};
}

export const contentOf = (f: Filled): TemplateContent => ({
	type: 'template',
	template: `${TEMPLATE}/${f.layout}`,
	slots: f.slots
});

/** The props the page's layout reads; the server refuses the others. */
export const propsOf = (f: Filled): Record<string, unknown> => ({
	ground: f.ground,
	...(f.layout === 'cover' ? { drawing: f.drawing } : {}),
	...(f.layout === 'body' ? { page_number: f.number } : {})
});

/** True when some words of the page hold a digit: the page then asks for its source. */
export const hasNumber = (f: Filled) => Object.entries(f.slots).some(([name, words]) => name !== 'source' && /[0-9۰-۹٠-٩]/.test(words));

/** The slot the server refused, from a problem's field codes. */
export function refusedSlot(codes: Record<string, unknown> | undefined): { page: number; slot: string; code: string } | null {
	for (const [pointer, code] of Object.entries(codes ?? {})) {
		const at = /pages\[(\d+)\]\.slots\.(\w+)$/.exec(pointer);
		if (at) return { page: Number(at[1]), slot: at[2], code: String(code) };
	}
	return null;
}
