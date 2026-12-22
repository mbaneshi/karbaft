// The page editor's DOM for one doc, used to prove that with the page
// builder off and no container on the page the editor is today's (UI
// primitives stage 5b-2, decision B17). Svelte's scoped-style classes, its
// comment anchors and the white space between tags are dropped: they say
// which component drew an element, not what the owner is shown.
import type { BlockDef } from '$lib/types';

const choice = (label: string, values: string[]) => ({
	type: ['string', 'null'],
	enum: [...values, null],
	'x-label': label,
	'x-labels': [...values, 'پیش‌فرض']
});

export const domField = {
	'x-widget': 'blocks',
	'x-blocks': [
		{
			type: 'hero',
			label: 'بنر',
			group: 'intro',
			hint: 'عنوان بزرگ در آغاز صفحه.',
			schema: { type: 'object', required: ['title'], properties: { title: { type: 'string', 'x-label': 'عنوان' } } },
			variants: [
				{ id: 'centered', label: 'وسط‌چین', hint: 'وسط، روی کادر.', description: '' },
				{ id: 'split', label: 'با تصویر', hint: 'متن یک طرف، تصویر طرف دیگر.', description: '' }
			]
		},
		{ type: 'text', label: 'متن', group: 'content', schema: { type: 'object', properties: { markdown: { type: 'string', 'x-label': 'متن' } } } },
		{ type: 'header', label: 'سربرگ سایت', group: 'chrome', schema: { type: 'object', properties: {} } }
	] as BlockDef[],
	'x-block-groups': [
		{ id: 'intro', label: 'معرفی' },
		{ id: 'content', label: 'محتوا' },
		{ id: 'chrome', label: 'سربرگ و پانویس' }
	],
	'x-style': {
		section: {
			type: 'object',
			'x-order': ['surface', 'gap'],
			properties: { surface: choice('رنگ زمینه', ['light', 'muted']), gap: choice('فاصلهٔ میان بلوک‌ها', ['s', 'm']) }
		},
		block: { type: 'object', 'x-order': ['space_after'], properties: { space_after: choice('فاصلهٔ پس از بلوک', ['s', 'm']) } }
	}
};

export const domDoc = () => ({
	sections: [
		{
			id: 'section-1',
			band: 'muted',
			blocks: [
				{ id: 'h1', type: 'hero', variant: 'split', props: { title: 'سلام' } },
				{ id: 't1', type: 'text', props: { markdown: 'یک' }, style: { space_after: 'm' } }
			]
		},
		{ id: 'section-2', blocks: [{ id: 't2', type: 'text', props: { markdown: 'دو' } }] }
	]
});

// Works on a copy of the tree, not on its HTML text: comments are removed as
// nodes and the scoped classes as class tokens, so nothing is stripped by
// pattern from markup.
export const dom = (el: Element) => {
	const copy = el.cloneNode(true) as Element;
	const walker = document.createTreeWalker(copy, NodeFilter.SHOW_COMMENT);
	const comments: Node[] = [];
	while (walker.nextNode()) comments.push(walker.currentNode);
	for (const c of comments) c.parentNode?.removeChild(c);
	for (const e of copy.querySelectorAll('[class]')) {
		for (const c of [...e.classList]) if (/^svelte-[a-z0-9]+$/.test(c)) e.classList.remove(c);
		if (e.classList.length === 0) e.removeAttribute('class');
	}
	return copy.innerHTML.replace(/>\s+</g, '><').replace(/></g, '>\n<');
};
