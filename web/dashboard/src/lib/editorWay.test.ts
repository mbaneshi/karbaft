import { afterEach, describe, expect, it } from 'vitest';
import { openingWay, publicPath, rememberWay, rememberedWay } from './editorWay';

afterEach(() => localStorage.clear());

describe('what the page editor opens on', () => {
	it('opens on the chat where the assistant can answer', () => {
		expect(openingWay(true, null)).toBe('talk');
	});

	it('opens on the form where it cannot, whatever was chosen before', () => {
		expect(openingWay(false, null)).toBe('form');
		expect(openingWay(false, 'talk')).toBe('form');
	});

	it('keeps the person’s last choice where that way is available', () => {
		rememberWay('form');
		expect(openingWay(true, rememberedWay())).toBe('form');
		rememberWay('talk');
		expect(openingWay(true, rememberedWay())).toBe('talk');
	});

	it('ignores a stored value it does not know', () => {
		localStorage.setItem('karb.editor.way', 'canvas');
		expect(rememberedWay()).toBeNull();
	});
});

describe('the public address of a record', () => {
	it('is the page’s or the post’s own, and nothing for other types', () => {
		expect(publicPath('page', { slug: 'about' })).toBe('/about');
		expect(publicPath('post', { slug: 'tax-1405' })).toBe('/blog/tax-1405');
		expect(publicPath('faq_item', { slug: 'x' })).toBeNull();
		expect(publicPath('page', {})).toBeNull();
	});
});
