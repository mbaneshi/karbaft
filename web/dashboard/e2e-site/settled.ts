import type { Page } from '@playwright/test';

/**
 * Waits until the window stops changing. A drawing that draws itself is an
 * image, and an image does not hear of the reduced motion a test asks for.
 */
export async function settled(page: Page): Promise<void> {
	let last = await page.screenshot();
	for (let same = 0, tries = 0; same < 4 && tries < 60; tries++) {
		await page.waitForTimeout(250);
		const next = await page.screenshot();
		same = next.equals(last) ? same + 1 : 0;
		last = next;
	}
}
