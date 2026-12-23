import { render } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { SETTINGS } from '$lib/messages/settings';
import BriefChannel from './BriefChannel.svelte';

const T = SETTINGS.briefChannel;

describe('the morning brief says which channel tomorrow’s brief uses', () => {
	it('shows the sentence for the channel', () => {
		for (const channel of ['bale', 'sms', 'none'] as const) {
			const { container, unmount } = render(BriefChannel, { channel, ownBot: false });
			expect(container.textContent).toContain(T[channel]);
			expect(container.textContent).not.toContain(T.toBale);
			unmount();
		}
	});

	it('says how to get it by Bale when it goes by SMS and the site has a bot', () => {
		const { container } = render(BriefChannel, { channel: 'sms', ownBot: true });
		expect(container.textContent).toContain(T.toBale);
	});
});
