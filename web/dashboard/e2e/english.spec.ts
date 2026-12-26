import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * An English dashboard says the program's names in English. The text of a new
 * section is what visitors read, so it follows the site's language.
 */
const PAGE = {
	type: 'page',
	label: 'صفحه',
	label_plural: 'صفحه‌ها',
	title_field: 'title',
	schema: {
		type: 'object',
		required: ['title'],
		'x-order': ['title', 'doc'],
		properties: {
			title: { type: 'string', 'x-label': 'عنوان' },
			doc: {
				type: 'object',
				'x-label': 'محتوا',
				'x-widget': 'blocks',
				'x-block-groups': [{ id: 'intro', label: 'معرفی' }],
				'x-blocks': [
					{
						type: 'hero',
						version: 1,
						group: 'intro',
						kind: 'block',
						region: 'page',
						label: 'بنر بالای صفحه',
						slots: [],
						variants: [],
						fixtures: [{ title: 'کلینیک دندان‌پزشکی نمونه' }],
						schema: { type: 'object', 'x-order': ['title'], properties: { title: { type: 'string', 'x-label': 'عنوان' } } }
					}
				]
			}
		}
	}
};

async function newPage(page: Page, language: string) {
	await page.addInitScript(() => localStorage.setItem('karb.dashboard.lang', 'en'));
	const answers: Record<string, unknown> = {
		'/v1/modules': [{ id: 'site', name: 'site', enabled: true, entities: [PAGE] }],
		'/v1/site/info': { site_name: 'کافه نمونه', currency: 'IRR', language, operator_name: '', bale_bot: false }
	};
	await page.route('**/v1/**', (route) => {
		const answer = answers[new URL(route.request().url()).pathname];
		return answer && route.request().method() === 'GET' ? route.fulfill({ json: answer }) : route.fallback();
	});
	await open(page, '/e/page/new', 'light');
	await page.getByRole('button', { name: 'Add section' }).click();
	await page.getByRole('button', { name: 'Add a block to this section' }).click();
	await page.getByRole('dialog').getByRole('button', { name: /Top banner/ }).click();
}

for (const [language, sample] of [
	['fa', 'کلینیک دندان‌پزشکی نمونه'],
	['pt', 'Sample Dental Clinic']
] as const) {
	test(`a new section on a ${language} site starts with its sample; the labels are English`, async ({ page, external: _ }) => {
		await newPage(page, language);
		await expect(page.getByRole('textbox', { name: 'Title' }).last()).toHaveValue(sample);
	});
}

test('the arrows of an English page point the way it reads', async ({ page, external: _ }) => {
	await newPage(page, 'fa');
	const arrows = page.locator('nav svg[data-icon*="chevron-end"]').first();
	await expect(arrows).toHaveCSS('transform', 'matrix(-1, 0, 0, 1, 0, 0)');
});
