import { siteInfo } from '$lib/api/site';
import { knownTz, nowLocal } from '$lib/widgets/datetime';

/**
 * Today where the site is (`YYYY-MM-DD`), from the time zone every signed-in person is given;
 * null when it cannot be read, and then the form asks instead of taking the device's day.
 */
export const siteToday = (): Promise<string | null> =>
	siteInfo().then(
		(s) => (s.timezone ? nowLocal(knownTz(s.timezone)).day : null),
		() => null
	);
