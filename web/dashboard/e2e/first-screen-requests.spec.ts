import { expect, open, quiet, test } from './fixtures';

/**
 * The first screen asks the API for each address ONCE. A part of the page that needs an answer
 * another part already asked for (the module list, the site's name) takes the shared one:
 * `request()` in `src/lib/api/core.ts` lets a second GET for the same address ride on the first
 * while it is under way, and `modules()` keeps its answer until something is written. The
 * program sent `/v1/modules` seven times on one first screen (231 KB each, 72 % of the screen)
 * before this.
 *
 * An address asked for more than once must be named here, with the reason.
 */
const ASKED_MORE_THAN_ONCE: Record<string, string> = {
	// nothing yet: write the address and the reason here, never a wildcard
};

for (const path of ['/', '/modules', '/settings/site']) {
	test(`the first screen of ${path} asks the API for no address twice`, async ({ page, external }) => {
		void external;
		const asked = new Map<string, number>();
		page.on('request', (r) => {
			const url = new URL(r.url());
			if (!url.pathname.startsWith('/v1/')) return;
			const key = `${r.method()} ${url.pathname}${url.search}`;
			asked.set(key, (asked.get(key) ?? 0) + 1);
		});
		await open(page, path, 'light');
		await quiet(page);
		expect(asked.size, 'the screen asked the API for something').toBeGreaterThan(0);
		const twice = [...asked].filter(([key, n]) => n > 1 && !(key in ASKED_MORE_THAN_ONCE));
		expect(twice, 'addresses asked for more than once, and how often').toEqual([]);
	});
}
