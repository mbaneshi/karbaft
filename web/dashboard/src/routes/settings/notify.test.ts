import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import SchemaForm from '$lib/SchemaForm.svelte';
import { SETTINGS } from '$lib/messages/settings';
import { settingsValue } from '$lib/entityPayload';
import fixture from '../../../e2e/fixtures/settings.json';
import type { Group } from '$lib/types';
import { withoutBaleChat } from './notify';

const notify = (fixture.schema.groups as unknown as Group[]).find((g) => g.group === 'notify')!;

describe('notify settings without the site\'s own Bale bot', () => {
	it('shows the SMS field and not the Bale chat field', () => {
		const value = settingsValue(notify.schema, {});
		render(SchemaForm, { schema: withoutBaleChat(notify.schema), value });
		expect(screen.getByLabelText('موبایل برای اعلان پیامکی')).toBeInTheDocument();
		expect(screen.queryByText('گفتگوی بله')).toBeNull();
		expect(screen.queryByRole('button', { name: SETTINGS.bale.getCode })).toBeNull();
	});

	it('saves with the stored Bale chat untouched', async () => {
		const onsubmit = vi.fn();
		const value = settingsValue(notify.schema, { bale_chat_id: '77', sms_phone: null });
		render(SchemaForm, { schema: withoutBaleChat(notify.schema), value, onsubmit });
		await fireEvent.input(screen.getByLabelText('موبایل برای اعلان پیامکی'), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		expect(onsubmit).toHaveBeenCalledWith({ bale_chat_id: '77', sms_phone: '09121234567' });
	});

	it('leaves the server schema as it was', () => {
		withoutBaleChat(notify.schema);
		expect(notify.schema.properties?.bale_chat_id?.['x-hidden']).toBeUndefined();
	});

	it('the notice no longer says nothing needs doing', () => {
		expect(SETTINGS.official.soon).not.toContain('کاری لازم نیست');
		expect(SETTINGS.official.body).not.toContain('لازم نیست');
	});
});
