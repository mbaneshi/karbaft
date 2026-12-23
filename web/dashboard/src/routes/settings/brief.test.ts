import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { SETTINGS } from '$lib/messages/settings';
import BriefChannel from './BriefChannel.svelte';
import { briefChannel } from './notify';

describe('the morning brief says which channel it uses', () => {
	it('takes Bale first, SMS only without it', () => {
		expect(briefChannel({ bale_chat_id: '77', sms_phone: '09121234567' })).toBe('bale');
		expect(briefChannel({ bale_chat_id: null, sms_phone: '09121234567' })).toBe('sms');
		expect(briefChannel({ sms_phone: ' ' })).toBe('none');
	});

	it('shows the sentence for the channel', () => {
		render(BriefChannel, { channel: 'sms' });
		expect(screen.getByText(SETTINGS.briefChannel.sms, { exact: false })).toBeInTheDocument();
	});
});
