/**
 * A page's head is the frame's: a document says it with `view-head`, so the
 * assistant, the pictures and the order of a page have one place for it. A
 * piece that draws a head of its own is an exception, by name, and each name
 * says what will end it:
 *
 * - `look`: a second button with an icon; `view-action` has no such look yet.
 * - `readonly`: a button to a page that writes, not drawn on a read-only screen.
 * - `right`: a button not drawn without the right of the page it leads to. That right comes from
 *   the page, not from the document.
 * - `window`: a button that opens a window: `view-action` opening a `command-form`.
 *
 * The day one of the four is built, this turns red for every piece that names
 * only it, so the list empties itself.
 */
import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import served from '../../../e2e/fixtures/views.json';
import type { ViewDefinition } from '$lib/api/views';
import ViewAction from './ViewAction.svelte';

const PIECES = import.meta.glob('./*.svelte', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;

const DEFS = served.views as unknown as ViewDefinition[];

type Reason = 'look' | 'readonly' | 'right' | 'window';

const EXCEPTIONS: Record<string, Reason[]> = {
	'./AppointmentsDay.svelte': ['look', 'window', 'readonly', 'right'],
	'./ContentWeek.svelte': ['window'],
	'./CrmPipeline.svelte': ['look', 'readonly', 'right'],
	'./DaftarQuery.svelte': ['right'],
	'./DaftarTables.svelte': ['right']
};

/** Whether a button to a page that writes is drawn, with no right named in the document. */
function drawn(context?: Map<unknown, unknown>): boolean {
	const { unmount } = render(ViewAction, { props: { label: 'x', href: '/crm/import' }, context });
	const found = screen.queryByRole('button') !== null;
	unmount();
	return found;
}

const BUILT: Record<Reason, () => boolean> = {
	look: () => {
		const schema = DEFS.find((d) => d.type === 'view-action')!.schema as { properties: { look: { enum: string[] } } };
		return schema.properties.look.enum.includes('secondary');
	},
	readonly: () => !drawn(readOnlyContext()),
	// Somebody signed in who may only read something else: with nobody signed in every right counts as held.
	right: () => {
		session.perms = ['nothing:read'];
		try {
			return !drawn();
		} finally {
			session.perms = [];
		}
	},
	// Built the day a button can open one: `asks` knows the word. An address that is not required says nothing of it.
	window: () => {
		const schema = DEFS.find((d) => d.type === 'view-action')!.schema as { properties: { asks?: { enum: string[] } } };
		return DEFS.some((d) => d.type === 'command-form') && (schema.properties.asks?.enum.includes('window') ?? false);
	}
};

describe('a page head belongs to the frame', () => {
	it('five pieces draw their own, by name, and no sixth', () => {
		const own = Object.entries(PIECES)
			.filter(([file, code]) => file !== './ViewHead.svelte' && /PageHeader|<h1[\s>]/.test(code))
			.map(([file]) => file)
			.sort();
		expect(own).toEqual(Object.keys(EXCEPTIONS));
	});

	it.each(Object.entries(EXCEPTIONS))('%s still waits for something not built', (_, reasons) => {
		expect(reasons.length).toBeGreaterThan(0);
		expect(reasons.filter((r) => !BUILT[r]())).not.toEqual([]);
	});
});
