import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import Blocks from './Blocks.svelte';
import { UI } from '$lib/messages/ui';
import { reactive } from '$lib/testing/reactive.svelte';
import type { BlockDef } from '$lib/types';

// The piece group of the block picker (UI primitives stage 5c-2).
const settings = vi.hoisted(() => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/settings', () => settings);
const pieces = vi.hoisted(() => ({ listPieces: vi.fn(), savePiece: vi.fn(), adoptPiece: vi.fn(), pieceUses: vi.fn() }));
vi.mock('$lib/api/compositions', () => pieces);
const builder = (on: boolean) => settings.getSettings.mockResolvedValue({ value: { enabled: on }, version: on ? 1 : 0 });

const field = {
	'x-widget': 'blocks',
	'x-blocks': [{ type: 'text', label: 'متن', group: 'content', schema: { type: 'object', properties: { markdown: { type: 'string' } } } }] as BlockDef[],
	'x-block-groups': [{ id: 'content', label: 'محتوا' }]
};
const piece = (type: string, version: number, region = 'page') => ({
	id: `${type}-${version}`,
	version: 1,
	data: {
		type,
		version,
		label: `قطعهٔ ${type}`,
		hint: 'یک خط',
		description: '',
		region,
		schema: { type: 'object', properties: { title: { type: 'string' } } },
		variants: [{ id: 'card', label: 'کارت', body: { id: 'box', type: 'box', props: {} } }],
		slots: [{ name: 'media', label: 'تصویر', accepts: ['image'], max: 1 }],
		fixtures: [{ title: `نمونهٔ ${version}` }]
	}
});

function mount() {
	const value = reactive({ sections: [{ id: 's1', blocks: [] as Record<string, unknown>[] }] });
	render(Blocks, { props: { id: 'f-doc', label: 'محتوا', field: field as never, value: value as never } });
	return value;
}
async function openPicker() {
	await fireEvent.click(screen.getByRole('button', { name: new RegExp(UI.addBlockHere) }));
	return screen.findByRole('dialog');
}

describe('PiecePicker', () => {
	beforeEach(() => {
		settings.getSettings.mockReset();
		pieces.listPieces.mockReset().mockResolvedValue([piece('lib_a', 1), piece('lib_a', 2), piece('lib_t', 1, 'page_template')]);
	});

	it("lists the site's pieces only with the builder on", async () => {
		builder(false);
		mount();
		await waitFor(() => expect(settings.getSettings).toHaveBeenCalledWith('layout'));
		let dialog = await openPicker();
		expect(within(dialog).queryByText(UI.sitePieces)).toBeNull();
		expect(pieces.listPieces).not.toHaveBeenCalled();
		await fireEvent.keyDown(dialog, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());

		builder(true);
		document.body.innerHTML = '';
		mount();
		await waitFor(() => expect(pieces.listPieces).toHaveBeenCalled());
		dialog = await openPicker();
		const group = await within(dialog).findByRole('region', { name: UI.sitePieces });
		// The latest version of each type; the page template is not placeable.
		expect(within(group).getAllByRole('button').map((b) => b.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['قطعهٔ lib_a یک خط']);
	});

	it('placing a piece adds an instance at its latest version', async () => {
		builder(true);
		const value = mount();
		await waitFor(() => expect(pieces.listPieces).toHaveBeenCalled());
		const dialog = await openPicker();
		await fireEvent.click(await within(dialog).findByRole('button', { name: /قطعهٔ lib_a/ }));
		const [b] = value.sections[0].blocks;
		expect(b).toMatchObject({ type: 'lib_a', version: 2, props: { title: 'نمونهٔ 2' } });
		expect(b.children).toEqual([{ id: `${b.id}-media`, type: 'slot', props: { name: 'media' }, children: [] }]);
	});
});
