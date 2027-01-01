import { expect, open, quiet, test } from './fixtures';

/**
 * A page with its own drawing and a switch carries nothing of the other way
 * while the switch is off: an owner would get something slower and nothing for
 * it. `hidden-parts` is a class only `ViewTree` draws, so a script that holds
 * it holds the tree. With the switch on it must be there, or this test sees
 * nothing.
 */
// Switched on in the code (screens/switch.ts): these load it either way.
const ON = ['guide', 'outbox', 'daftar', 'translations', 'shop', 'files', 'wallet',
	'content/week',
	'shop/settings',
];

// /daftar/query is not here: a chunk it shares already held the tree before it had a switch.
for (const tree of [false, true]) {
	test.describe(`switch ${tree ? 'on' : 'off'}`, () => {
		test.use({ tree });
		for (const path of ['guide', 'outbox', 'daftar', 'translations', 'crm/import', 'charges/setup', 'crm', 'appointments', 'content/week', 'crm/queue', 'modules', 'shop/orders', 'shop/settings', 'shop', 'files', 'appointments/all', 'appointments/past', 'charges', 'charges/expenses', 'charges/leases', 'wallet'])
			test(`/${path} ${tree || ON.includes(path) ? 'loads' : 'does not load'} the view tree`, async ({ page, external }) => {
				void external;
				const scripts: Promise<string>[] = [];
				page.on('response', (r) => {
					if (new URL(r.url()).pathname.endsWith('.js')) scripts.push(r.text());
				});
				await open(page, `/${path}`, 'light');
				await quiet(page);
				expect((await Promise.all(scripts)).some((s) => s.includes('hidden-parts'))).toBe(tree || ON.includes(path));
			});
	});
}
