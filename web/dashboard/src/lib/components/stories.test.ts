import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import DialogStory from './Dialog.story.svelte';
import SheetStory from './Sheet.story.svelte';
import ToasterStory from './Toaster.story.svelte';
import TooltipStory from './Tooltip.story.svelte';
import Toaster from './Toaster.svelte';
import { toasts } from './toast.svelte';

/** Catalog stories (#618): closed on render, one trigger that reports its state, nothing left behind. */
const trigger = (c: HTMLElement) => c.querySelector<HTMLElement>('[data-overlay-trigger]')!;

describe('overlay stories', () => {
	afterEach(() => vi.useRealTimers());

	it('Dialog: closed with a trigger; the trigger opens it and reports open', async () => {
		const { container } = render(DialogStory, { triggerLabel: 'باز کن', title: 'عنوان', body: 'بدنه', confirm: 'تأیید' });
		expect(screen.queryByRole('dialog')).toBeNull();
		expect(trigger(container)).toHaveAttribute('data-state', 'closed');
		await fireEvent.click(trigger(container));
		expect(await screen.findByRole('dialog', { name: 'عنوان' })).toHaveTextContent('بدنه');
		expect(trigger(container)).toHaveAttribute('data-state', 'open');
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید' }));
		await waitFor(() => expect(trigger(container)).toHaveAttribute('data-state', 'closed'));
	});

	it('Sheet: its own button opens it and reports open', async () => {
		const { container } = render(SheetStory, { triggerLabel: 'باز کن', title: 'برگه', side: 'bottom', body: 'محتوا' });
		expect(screen.queryByRole('dialog')).toBeNull();
		expect(trigger(container)).toHaveAttribute('data-state', 'closed');
		await fireEvent.click(trigger(container));
		expect(await screen.findByRole('dialog', { name: 'برگه' })).toHaveClass('kit-sheet-bottom');
		expect(trigger(container)).toHaveAttribute('data-state', 'open');
		expect(trigger(container)).toHaveAttribute('aria-expanded', 'true');
	});

	it('Tooltip: the trigger is a kit button carrying the tooltip props', () => {
		const { container } = render(TooltipStory, { text: 'راهنما', triggerLabel: 'دکمه' });
		const t = trigger(container);
		expect(t).toHaveAccessibleName('دکمه');
		expect(t).toHaveAttribute('data-state', 'closed');
		expect(t).toHaveClass('btn');
	});

	it('Toaster: toasts stay until closed, Escape takes them away, unmount leaves none behind', async () => {
		vi.useFakeTimers();
		render(Toaster);
		const items = [
			{ text: 'یک', tone: 'info' as const },
			{ text: 'دو', tone: 'danger' as const }
		];
		const story = render(ToasterStory, { triggerLabel: 'نشان بده', items });
		const t = trigger(story.container);
		expect(toasts.items).toHaveLength(0);
		expect(t).toHaveAttribute('data-state', 'closed');
		await fireEvent.click(t);
		expect(toasts.items.map((x) => x.text)).toEqual(['یک', 'دو']);
		expect(t).toHaveAttribute('data-state', 'open');
		await vi.advanceTimersByTimeAsync(60_000);
		expect(screen.getByRole('alert')).toHaveTextContent('دو');
		await fireEvent.keyDown(window, { key: 'Escape' });
		expect(toasts.items).toHaveLength(0);
		expect(t).toHaveAttribute('data-state', 'closed');
		await fireEvent.click(t);
		await fireEvent.click(t);
		expect(toasts.items).toHaveLength(2); // a second press replaces, never doubles
		story.unmount();
		expect(toasts.items).toHaveLength(0);
	});

	it('Toaster: other toasts in the store are left alone', async () => {
		const other = toasts.show('دیگری', 'info', 0);
		const story = render(ToasterStory, { triggerLabel: 'نشان بده', items: [{ text: 'یک', tone: 'success' }] });
		await fireEvent.click(trigger(story.container));
		await fireEvent.keyDown(window, { key: 'Escape' });
		expect(toasts.items.map((x) => x.id)).toEqual([other]);
		story.unmount();
		toasts.dismiss(other);
	});
});
