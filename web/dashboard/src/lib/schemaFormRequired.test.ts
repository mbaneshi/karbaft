import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { formatJ, fromIso, toIso, today } from '$lib/components/jalaliCalendar';
import { emptyFor, entityPayload, fillDefaults } from '$lib/entityPayload';
import { KIT } from '$lib/messages/kit';
import { session } from '$lib/session.svelte';
import { bound } from '$lib/testing/reactive.svelte';
import SchemaForm from '$lib/SchemaForm.svelte';
import type { ObjectSchema } from '$lib/types';

const schema: ObjectSchema = {
	type: 'object',
	required: ['title', 'price', 'day', 'open'],
	'x-order': ['title', 'note', 'price', 'day', 'until', 'open'],
	properties: {
		title: { type: 'string', 'x-label': 'عنوان' },
		note: { type: 'string', 'x-label': 'یادداشت' },
		price: { type: 'integer', minimum: 0, 'x-label': 'قیمت', 'x-money': true },
		day: { type: 'string', 'x-label': 'روز جلسه', 'x-widget': 'date' },
		until: { type: 'string', 'x-label': 'تا روز', 'x-widget': 'date' },
		open: { type: 'boolean', 'x-label': 'باز است' }
	}
};
const draft = () => {
	const d: Record<string, unknown> = {};
	fillDefaults(schema, d);
	return d;
};

afterEach(() => {
	cleanup();
	session.currency = '';
});

describe('a form drawn from its schema', () => {
	it('stars the required fields and no other; a switch always has an answer', () => {
		session.currency = 'IRR';
		const { container } = render(SchemaForm, { schema, value: draft(), bare: true });
		const starred = [...container.querySelectorAll<HTMLLabelElement>('label.req')].map((l) => l.htmlFor);
		expect(starred).toEqual(['f-title', 'f-price', 'f-day']);
	});

	it.each(['IRR', 'EUR'])('starts an amount empty (%s), and leaves it out until one is typed', (currency) => {
		session.currency = currency;
		render(SchemaForm, { schema, value: draft(), bare: true });
		expect(screen.getByLabelText(/^قیمت/)).toHaveValue('');
		expect(emptyFor(schema.properties!.price)).toBeNull();
		expect(entityPayload(schema, { price: null })).not.toHaveProperty('price');
	});

	it('keeps a 0 that was typed, in a required amount and in an optional one', () => {
		expect(entityPayload(schema, { price: 0 })).toEqual({ price: 0 });
		expect(entityPayload({ ...schema, required: [] }, { price: 0 })).toEqual({ price: 0 });
	});

	it('shows an empty day as a pick to make, and writes the ISO day', async () => {
		const props = bound(draft(), { schema, bare: true });
		render(SchemaForm, props as never);
		const day = screen.getByLabelText(/^روز جلسه/);
		expect(day).toHaveTextContent(KIT.pickDate);
		expect(day).toHaveAttribute('id', 'f-day');
		await fireEvent.click(day);
		// A required day cannot be cleared; an optional one can.
		await fireEvent.click(await screen.findByRole('button', { name: KIT.today }));
		expect(screen.queryByRole('button', { name: KIT.clear })).toBeNull();
		const iso = toIso(today());
		await waitFor(() => expect((props.value as Record<string, unknown>).day).toBe(iso));
		expect(day).toHaveTextContent(formatJ(fromIso(iso)!));
		await fireEvent.click(screen.getByLabelText(/^تا روز/));
		expect(await screen.findByRole('button', { name: KIT.clear })).toBeInTheDocument();
	});

	it('puts the server’s reason under an empty required day', () => {
		render(SchemaForm, { schema, value: draft(), bare: true, errorCodes: { '/day': 'required' } });
		expect(screen.getByLabelText(/^روز جلسه/)).toHaveAttribute('aria-invalid', 'true');
		expect(screen.getByText('این خانه لازم است.')).toBeInTheDocument();
	});
});
