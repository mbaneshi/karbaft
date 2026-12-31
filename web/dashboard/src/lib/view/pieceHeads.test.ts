/**
 * A page's head is the frame's: a document says it with `view-head`, so the
 * assistant, the pictures and the order of a page have one place for it. A
 * piece that draws a head of its own is an exception, by name, and each name
 * says what will end it:
 *
 * - `look`: a second button with an icon; `view-action` has no such look yet.
 * - `hidden`: a button hidden on a read-only screen or without its right. The
 *   right is to come from the page or command the button leads to, not from the
 *   document.
 * - `window`: a button that opens a window; comes with the standing command form.
 *
 * The day one of the three is built, this turns red for every piece that names
 * only it, so the list empties itself.
 */
import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { readOnlyContext } from '$lib/readOnly';
import served from '../../../e2e/fixtures/views.json';
import type { ViewDefinition } from '$lib/api/views';
import ViewAction from './ViewAction.svelte';

const PIECES = import.meta.glob('./*.svelte', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;

const DEFS = served.views as unknown as ViewDefinition[];

type Reason = 'look' | 'hidden' | 'window';

const EXCEPTIONS: Record<string, Reason[]> = {
	'./AppointmentsDay.svelte': ['look', 'window', 'hidden'],
	'./ContentWeek.svelte': ['window'],
	'./CrmPipeline.svelte': ['look', 'hidden'],
	'./DaftarQuery.svelte': ['hidden'],
	'./DaftarTables.svelte': ['hidden']
};

const BUILT: Record<Reason, () => boolean> = {
	look: () => {
		const schema = DEFS.find((d) => d.type === 'view-action')!.schema as { properties: { look: { enum: string[] } } };
		return schema.properties.look.enum.includes('secondary');
	},
	// A button to a page that writes, on a read-only screen, with no right named in the document.
	hidden: () => {
		const { unmount } = render(ViewAction, { props: { label: 'x', href: '/crm/import' }, context: readOnlyContext() });
		const drawn = screen.queryByRole('button') !== null;
		unmount();
		return !drawn;
	},
	window: () => DEFS.some((d) => d.type === 'command-form')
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
