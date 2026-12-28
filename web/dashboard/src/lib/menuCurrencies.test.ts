import { describe, expect, it } from 'vitest';
import { routeCurrencies } from './menu';

/**
 * A screen that counts in whole rials shows wrong amounts on a site whose currency is another
 * (a hundred euros read as a hundred rials). The folder says so, once, in its `menu.ts`:
 *
 *     export const currencies = ['IRR'];
 *
 * and the menu then leaves it out on any other currency and its address is closed (lib/menu.ts).
 * A folder that says nothing handles all currencies, which is right for most: so this test
 * finds the folders that USE the rial helpers (`rial()`, `toman()`, `MONEY.rial`) and do not say
 * it, and fails with what to write. A folder that uses them on purpose without being limited
 * (it shows a rial amount only where the site is rial, by its own check) is named below, with the
 * reason. A screen that disappears on somebody's site is the founder's to know: write it down.
 */
const files = import.meta.glob(['../routes/*/**/*.{ts,svelte}', '!../routes/**/*.test.ts', '!../routes/**/menu.ts'], {
	query: '?raw',
	import: 'default',
	eager: true
}) as Record<string, string>;

const USES_RIAL = /\b(?:rial|toman)\(|\bMONEY\.rial\b/;

/** `folder`: why it uses the rial helpers and is not limited to a currency. */
const NOT_LIMITED: Record<string, string> = {
	crm: 'handles both itself: toman only on a rial site, and showAmount in the site\'s own currency on another (routes/crm/+page.svelte checks isForeign)',
	sales:
		'UNDECIDED, FOUND BY THIS TEST, for the founder: the deal list and the numbers screen show stored values as toman (ADR 0003) with no currency check, so on a euro site they would read euro cents as toman; only the row dialog checks. Not closed here: a screen that disappears on a site is the founder\'s to know'
};

function folderOf(file: string): string {
	return file.split('/')[2];
}

function offenders(): string[] {
	const using = new Set<string>();
	for (const [file, text] of Object.entries(files)) if (USES_RIAL.test(text)) using.add(folderOf(file));
	return [...using].filter((f) => !(f in routeCurrencies) && !(f in NOT_LIMITED)).sort();
}

describe('a screen that counts in rials says which currencies it handles', () => {
	it('knows the four that do', () => {
		expect(Object.keys(routeCurrencies).sort()).toEqual(['charges', 'plans', 'usage', 'wallet']);
		for (const f of Object.keys(routeCurrencies)) expect(routeCurrencies[f], f).toEqual(['IRR']);
	});

	it('finds no screen that uses the rial helpers without saying it', () => {
		expect(
			offenders(),
			"these folders use rial(), toman() or MONEY.rial and say nothing about currencies: add `export const currencies = ['IRR'];` to the folder's menu.ts (the menu then leaves the screen out on another currency, and its address is closed), or name it in NOT_LIMITED with the reason"
		).toEqual([]);
	});

	it('lists only folders that still use them without a limit', () => {
		const using = new Set(Object.entries(files).filter(([, t]) => USES_RIAL.test(t)).map(([f]) => folderOf(f)));
		expect(Object.keys(NOT_LIMITED).filter((f) => !using.has(f) || f in routeCurrencies)).toEqual([]);
	});
});
