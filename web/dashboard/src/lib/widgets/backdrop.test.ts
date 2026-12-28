import { describe, expect, it } from 'vitest';
import { backdropStyle } from './backdrop';

describe('a picture behind a box', () => {
	it('sets the inverse surface and a strong scrim when the box has neither', () => {
		expect(backdropStyle('box', { backdrop: '/media/01A' }, undefined)).toEqual({ surface: 'inverse', scrim: 'strong' });
	});
	it('keeps the scrim the owner chose and only adds what is missing', () => {
		expect(backdropStyle('box', { backdrop: '/media/01A' }, { surface: 'inverse', scrim: 'strong' })).toEqual({});
		expect(backdropStyle('box', { backdrop: '/media/01A' }, { scrim: 'strong' })).toEqual({ surface: 'inverse' });
		expect(backdropStyle('box', { backdrop: '/media/01A' }, { surface: 'muted', scrim: 'strong' })).toEqual({ surface: 'inverse' });
	});
	it('touches nothing without a picture, and nothing that is not a box', () => {
		expect(backdropStyle('box', {}, undefined)).toEqual({});
		expect(backdropStyle('box', { backdrop: '' }, { surface: 'muted' })).toEqual({});
		expect(backdropStyle('stack', { backdrop: '/media/01A' }, undefined)).toEqual({});
	});
});
