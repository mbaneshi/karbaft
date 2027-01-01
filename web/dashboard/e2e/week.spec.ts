import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, quiet, SIZES, test } from './fixtures';

/**
 * The window in front of a send (docs/door-asks.md): by keyboard, on a phone and a desktop, in
 * both modes. The API is mocked; nothing is sent anywhere.
 */
const PATH = '/content/week';
const item = { id: 'i1', post_id: 'p1', channel: 'bale', day: '2026-12-08', title: 'حراج آخر هفته', text: 'حراج آخر هفته', state: 'planned' };
const WEEK = {
	today: '2026-12-08',
	days: [{ day: '2026-12-08', items: [item] }],
	missed: [],
	posts: [],
	channel: true,
	handle: '@sample_cafe'
};
const post = { title: 'حراج آخر هفته', body: 'پنج‌شنبه و جمعه همهٔ نوشیدنی‌ها با تخفیف.', published: false };
const question = (confirm: string, text: string) => ({
	status: 409,
	json: {
		code: 'command.confirmation_needed',
		title: 'Conflict',
		status: 409,
		preview: { before: null, after: { channel: 'bale', handle: '@sample_cafe', text, note: 'پیام کانال را از این‌جا نمی‌توان پس گرفت.' } },
		confirm
	}
});
const FIRST = `${post.title}\n\n${post.body}`;
const SECOND = `${post.title}\n\n${post.body} تا ساعت ۲۲.`;

/** The server: a send is asked about; the first yes finds the text changed, the second runs. */
async function mock(page: Page) {
	const sent: (string | undefined)[] = [];
	await page.route('**/v1/site/info', (r) => r.fulfill({ json: { site_name: 'کافه نمونه', operator_name: 'نمونه', bale_bot: true } }));
	await page.route('**/v1/commands/content.plan.week', (r) => r.fulfill({ json: WEEK }));
	await page.route('**/v1/entities/post/p1', (r) => r.fulfill({ json: { id: 'p1', version: 4, data: post } }));
	await page.route('**/v1/commands/content.post.send', (r) => {
		const confirm = r.request().headers()['x-karb-confirm'];
		sent.push(confirm);
		if (confirm === 'b') return r.fulfill({ json: { already: false } });
		return r.fulfill(confirm === 'a' ? question('b', SECOND) : question('a', FIRST));
	});
	return sent;
}

for (const size of SIZES)
	for (const mode of MODES)
		test(`send by keyboard ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			const sent = await mock(page);
			await open(page, PATH, mode);
			await quiet(page);
			const opener = page.getByRole('button', { name: 'منتشر کن', exact: true });
			await opener.focus();
			await page.keyboard.press('Enter');
			const dialog = page.getByRole('dialog');
			await expect(dialog.getByTestId('publish-preview')).toContainText('@sample_cafe');
			const yes = dialog.getByRole('button', { name: /بله، منتشر کن/ });
			const clean = async () => expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
			await clean();
			expect(sent).toEqual([]);

			// Yes: the website, then the door's question. Nothing has gone to the channel.
			await yes.focus();
			await page.keyboard.press('Enter');
			await expect(dialog.getByTestId('door-preview')).toContainText('همین حالا');
			await quiet(page);
			expect(sent).toEqual([undefined]);
			await clean();
			// The keyboard is still inside the window, and on no button that sends.
			await expect.poll(() => page.evaluate(() => !!document.activeElement?.closest('[role="dialog"]'))).toBe(true);
			await page.keyboard.press('Enter');
			await quiet(page);
			if (await dialog.isHidden()) throw new Error('a second Enter answered the question');
			expect(sent).toEqual([undefined]);

			await yes.focus();
			await page.keyboard.press('Enter');
			await expect(dialog).toContainText('تا ساعت ۲۲');
			await quiet(page);
			expect(sent).toEqual([undefined, 'a']);
			await clean();

			await yes.focus();
			await page.keyboard.press('Enter');
			await expect(dialog).toBeHidden();
			expect(sent).toEqual([undefined, 'a', 'b']);
		});
