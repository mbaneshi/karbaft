import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { INBOX } from './messages';
import Preview from './Preview.svelte';
import { segments } from './text';

const show = (field: string, before: unknown, after: unknown, label = 'توضیحات') =>
	render(Preview, { changes: [{ field, before, after }], labels: { [field]: label } }).container;

describe('a proposed value on screen', () => {
	it('keeps_line_breaks', () => {
		const c = show('description', 'a', 'خط اول\nخط دوم');
		expect(c.querySelector('td.after .plain')?.textContent).toBe('خط اول\nخط دوم');
	});
	it('shows_direction_controls_as_marks', () => {
		const c = show('description', 'a', 'abc\u202Edef\u2066');
		expect(c.querySelector('td.after')?.textContent).toContain('abc⟨RLO⟩def⟨LRI⟩');
		expect(c.textContent).not.toMatch(/[\u202e\u2066]/);
	});
	it('isolates_numbers_left_to_right', () => {
		expect(segments('تماس +98 912 123 4567 با ۲۰٪')).toEqual([
			{ kind: 'plain', text: 'تماس ' },
			{ kind: 'number', text: '+98 912 123 4567' },
			{ kind: 'plain', text: ' با ' },
			{ kind: 'number', text: '۲۰٪' }
		]);
		const c = show('description', 'a', 'کد 12-34');
		expect(c.querySelector('td.after bdi[dir="ltr"]')?.textContent).toBe('12-34');
	});
	it('counts_and_shows_photos_never_json', () => {
		const c = show('photos', [], [{ image: 'm1', alt: 'نما' }, { image: 'https://elsewhere.test/a.jpg', alt: '' }]);
		expect(c.querySelector('td.after')?.textContent).toContain(INBOX.photos('۲'));
		expect([...c.querySelectorAll('img')].map((i) => i.getAttribute('src'))).toEqual(['/media/m1?w=160']);
		expect(c.textContent).not.toContain('{');
	});
	it.each([[''], [undefined], [[]]])('says_in_words_that_a_field_becomes_empty %#', (after) => {
		const c = show('description', 'متن', after);
		expect(screen.getByText(INBOX.removed('توضیحات'))).toBe(c.querySelector('td.removed'));
	});
});
