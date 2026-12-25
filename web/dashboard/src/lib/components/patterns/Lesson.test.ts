import { render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { GUIDE } from '$lib/messages/guide';
import { website } from '$lib/lessons/website';
import { domain } from '$lib/lessons/domain';
import type { Lesson as LessonT } from '$lib/lessons/types';
import Lesson from './Lesson.svelte';

const here = (n: string) => `/media/${n}`;
const bare: LessonT = { ...website, screen: undefined, media: undefined };
const video: LessonT = { ...bare, media: { src: 'a.mp4', kind: 'video', alt: 'نمایش', bytes: 1 } };

function motion(reduce: boolean) {
	vi.stubGlobal('matchMedia', (q: string) => ({ matches: reduce && q.includes('reduce'), media: q, addEventListener() {}, removeEventListener() {} }));
}
afterEach(() => vi.unstubAllGlobals());

describe('lesson', () => {
	it('draws the parts in order', () => {
		const { container } = render(Lesson, { lesson: bare });
		const text = container.textContent ?? '';
		const at = [bare.title, bare.answer, bare.comparison, bare.steps[0], GUIDE.yours, GUIDE.ours(''), GUIDE.words, bare.words[2].meaning].map((s) => text.indexOf(s));
		expect(at.every((i) => i >= 0)).toBe(true);
		expect([...at].sort((a, b) => a - b)).toEqual(at);
		const ol = container.querySelector('ol')!;
		expect(within(ol).getAllByRole('listitem')).toHaveLength(bare.steps.length);
		expect(screen.getByRole('heading', { name: GUIDE.yours })).toBeInTheDocument();
		expect(screen.getByRole('heading', { name: GUIDE.ours('') })).toBeInTheDocument();
	});

	it('no media and no screen draw nothing for them', () => {
		const { container } = render(Lesson, { lesson: bare });
		expect(container.querySelector('figure, video, img, a')).toBeNull();
	});

	it('a screen link points at base + href', () => {
		render(Lesson, { lesson: website });
		const a = screen.getByRole('link', { name: GUIDE.goTo('تنظیمات سایت') });
		expect(a.getAttribute('href')).toMatch(/\/settings\/site$/);
	});

	it('the domain lesson shows the address it is served from, only when a host is given', () => {
		const { container, unmount } = render(Lesson, { lesson: { ...domain, screen: undefined }, host: 'demo.karbaft.ir' });
		expect(container.textContent).toContain(GUIDE.currentAddress);
		expect(container.querySelector('.address bdi')?.textContent).toBe('demo.karbaft.ir');
		expect(container.querySelector('.address bdi')?.getAttribute('dir')).toBe('ltr');
		unmount();
		const r = render(Lesson, { lesson: { ...domain, screen: undefined } });
		expect(r.container.textContent).not.toContain(GUIDE.currentAddress);
		r.unmount();
		const other = render(Lesson, { lesson: bare, host: 'demo.karbaft.ir' });
		expect(other.container.textContent).not.toContain(GUIDE.currentAddress);
	});

	it('a lesson whose media names no file draws no media', () => {
		const { container } = render(Lesson, { lesson: { ...bare, media: { src: 'nope.webp', kind: 'image', alt: 'x', bytes: 1 } } });
		expect(container.querySelector('figure, img, video')).toBeNull();
	});

	it('a video does not play by itself under reduced motion', () => {
		motion(true);
		const { container, unmount } = render(Lesson, { lesson: video, resolveMedia: here });
		let v = container.querySelector('video')!;
		expect(v.hasAttribute('controls')).toBe(true);
		expect(v.hasAttribute('autoplay')).toBe(false);
		unmount();
		motion(false);
		const r = render(Lesson, { lesson: video, resolveMedia: here });
		v = r.container.querySelector('video')!;
		for (const a of ['autoplay', 'loop', 'playsinline']) expect(v.hasAttribute(a), a).toBe(true);
		expect(v.muted).toBe(true);
	});
});
