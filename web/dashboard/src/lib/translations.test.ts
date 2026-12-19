import { describe, expect, it } from 'vitest';
import type { TranslationRow } from '$lib/api/translations';
import { TRANSLATIONS as T } from '$lib/messages/translations';
import { changes, dirOf, editable, pathLabel, progress } from './translations';

const row = (path: string, state: TranslationRow['state'], base: string | null, text: string | null): TranslationRow => ({ path, state, base, text });
const rows = [
	row('title', 'done', 'خانه', 'Home'),
	row('block:h1/title', 'missing', 'عنوان', null),
	row('block:f1/items/question#abc', 'stale', 'چرا؟', 'Why?'),
	row('block:f1/items/answer#old', 'orphan', null, 'Old')
];

describe('translation helpers', () => {
	it('leaves orphans out of the work and counts stale as translated', () => {
		expect(editable(rows)).toHaveLength(3);
		expect(progress(rows)).toEqual({ done: 2, total: 3 });
	});
	it('sends only the fields whose draft differs from the stored text', () => {
		const drafts = { title: 'Home', 'block:h1/title': ' Hello ', 'block:f1/items/question#abc': '', 'block:f1/items/answer#old': 'x' };
		expect(changes(rows, drafts)).toEqual({ 'block:h1/title': 'Hello', 'block:f1/items/question#abc': '' });
	});
	it('names list items, block props and the page title', () => {
		expect(pathLabel('title', T.fields)).toBe(T.fields.title);
		expect(pathLabel('block:f1/items/question#abc', T.fields)).toBe(T.fields.item('f1', 'items', 'question'));
		expect(pathLabel('block:h1/subtitle', T.fields)).toBe(T.fields.block('h1', 'subtitle'));
		expect(pathLabel('menu:/about/label', T.fields)).toBe('menu:/about/label');
		expect(pathLabel('body', T.fields)).toBe('متن');
	});
	it('writes English left to right and Arabic right to left', () => {
		expect([dirOf('en'), dirOf('ar')]).toEqual(['ltr', 'rtl']);
	});
});
