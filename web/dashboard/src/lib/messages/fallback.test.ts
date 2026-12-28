import { expect, it, vi } from 'vitest';

it('a Portuguese page load says an unknown failure in Portuguese', async () => {
	localStorage.setItem('karb.dashboard.lang', 'pt');
	vi.resetModules();
	try {
		const { problemMessage } = await import('./index');
		expect(problemMessage({ code: 'nothing.like.it' } as never)).toBe('Algo correu mal. Tente novamente.');
	} finally {
		localStorage.removeItem('karb.dashboard.lang');
		vi.resetModules();
	}
});
