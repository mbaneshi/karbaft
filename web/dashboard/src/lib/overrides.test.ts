import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { entityPayload, fillDefaults } from './entityPayload';
import SchemaForm from './SchemaForm.svelte';
import { reactive } from './testing/reactive.svelte';
import type { ObjectSchema } from './types';

const schema: ObjectSchema = {
	type: 'object',
	properties: {
		online: { type: ['boolean', 'null'], 'x-label': 'رزرو آنلاین' },
		buffer: { type: ['integer', 'null'], minimum: 0, 'x-label': 'فاصله' }
	}
};

describe('overrides', () => {
	it('nullable_override_can_be_cleared_to_inherit', async () => {
		const value = reactive<Record<string, unknown>>({});
		fillDefaults(schema, value);
		render(SchemaForm, { schema, value, bare: true });
		expect(screen.queryByRole('button', { name: 'بازگشت به پیش‌فرض' })).toBeNull();
		await fireEvent.click(screen.getByRole('switch', { name: 'رزرو آنلاین' }));
		expect(entityPayload(schema, value)).toMatchObject({ online: true });
		await fireEvent.click(screen.getAllByRole('button', { name: 'بازگشت به پیش‌فرض' })[0]);
		expect(value.online).toBeNull();
		expect('online' in entityPayload(schema, value, { online: true })).toBe(false);
		expect(screen.queryByRole('button', { name: 'بازگشت به پیش‌فرض' })).toBeNull();
	});

	it('nullable_number_stepper_starts_from_a_number', async () => {
		const value = reactive<Record<string, unknown>>({});
		fillDefaults(schema, value);
		expect(value.buffer).toBeNull();
		render(SchemaForm, { schema, value, bare: true });
		await fireEvent.click(screen.getByRole('button', { name: 'افزایش' }));
		expect(value.buffer).toBe(1);
	});
});
