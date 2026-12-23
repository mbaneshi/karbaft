import { describe, expect, it } from 'vitest';
import type { BlockDef } from '$lib/types';
import { summarize } from './sectionSummary';

const defs = [
	{ type: 'grid', label: 'شبکه', accepts: 'page' },
	{ type: 'heading', label: 'تیتر' },
	{ type: 'image', label: 'تصویر' },
	{ type: 'faq', label: 'پرسش‌ها' }
] as unknown as BlockDef[];

describe('a section in one line', () => {
	it('names what is inside containers, takes the first words and the pictures', () => {
		const s = summarize(
			[
				{
					id: 'g',
					type: 'grid',
					props: {},
					children: [
						{ id: 'i', type: 'image', props: { image_src: '/static/a.svg', image_alt: 'دندان' } },
						{ id: 'h', type: 'heading', props: { level: '2', text: '**خدمات** ما' } }
					]
				}
			],
			defs
		);
		expect(s).toEqual({ names: ['تصویر', 'تیتر'], words: 'دندان', pictures: [{ id: 'i', src: '/static/a.svg' }] });
	});

	it('reads words inside a list and skips addresses', () => {
		const s = summarize([{ id: 'f', type: 'faq', props: { items: [{ href: '/x', question: 'هزینه چقدر است؟' }] } }], defs);
		expect(s.words).toBe('هزینه چقدر است؟');
	});
});
