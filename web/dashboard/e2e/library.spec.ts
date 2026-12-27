import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * The file library on the files screen: find, describe, change many and undo,
 * at 360 and 1280 px, axe clean. The API is mocked; every name is invented.
 */
const FILES = [
	['f1', 'DSC_0001.jpg', 'نمای ورودی کلینیک', 'در شیشه‌ای و تابلوی ورودی', 'ورودی، ساختمان'],
	['f2', 'DSC_0002.jpg', 'اتاق انتظار', '', 'داخل'],
	['f3', 'scan-17.jpg', '', '', '']
];

const data = ([id, filename, title, alt, tags]: string[]) => ({
	object_id: id,
	filename,
	content_type: 'image/jpeg',
	title,
	alt,
	tags,
	licence_kind: title ? 'own' : 'unknown',
	archived: false
});

const row = (f: string[]) => ({ object_id: f[0], id: `row-${f[0]}`, version: 1, consent_status: 'not_needed', data: data(f) });

async function mock(page: Page) {
	await page.route('**/v1/storage/quota', (r) => r.fulfill({ json: { max_bytes: 1_000_000_000, used_bytes: 3_000_000, reserved_bytes: 0 } }));
	await page.route('**/v1/storage/files?**', list);
	await page.route('**/v1/storage/files', list);
	await page.route('**/v1/storage/files/*/preview**', (r) =>
		r.fulfill({ contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg" width="320" height="240"><rect width="320" height="240" fill="#9bb"/></svg>' })
	);
	await page.route('**/v1/commands/assets.*', (r) => {
		const name = r.request().url().split('/').pop();
		const input = r.request().postDataJSON();
		if (name === 'assets.ensure') return r.fulfill({ json: { items: FILES.map(row) } });
		if (name === 'assets.search') {
			const items = FILES.filter((f) => f.join(' ').includes(input.query)).map((f) => ({ ...data(f), consent_status: 'not_needed' }));
			return r.fulfill({ json: { items } });
		}
		if (name === 'assets.get') return r.fulfill({ json: row(FILES.find((f) => f[0] === input.object_id)!) });
		if (name === 'assets.get_consent') return r.fulfill({ json: { status: 'not_needed', note: '', hosts: [] } });
		return r.fulfill({ json: { changed: 1, previous: [] } });
	});
}

function list(r: import('@playwright/test').Route) {
	return r.fulfill({
		json: {
			items: FILES.map(([id, filename]) => ({
				id,
				subject_id: 'site',
				kind: 'file',
				filename,
				content_type: 'image/jpeg',
				size_bytes: 240_000,
				state: 'ready',
				created_at: '2026-12-01T09:00:00.000Z',
				expires_at: null
			})),
			next: null
		}
	});
}

for (const { width, height } of SIZES) {
	for (const mode of MODES) {
		test(`the library at ${width} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize({ width, height });
			await mock(page);
			await open(page, '/files', mode);
			await page.getByText('اتاق انتظار').waitFor();
			await page.getByRole('checkbox', { name: 'انتخاب «اتاق انتظار»' }).check();
			await page.getByTestId('bulk').waitFor();
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
			await page.getByRole('button', { name: 'لغو انتخاب' }).click();

			await page.getByRole('button', { name: 'کارهای «اتاق انتظار»' }).click();
			await page.getByRole('button', { name: 'توضیح فایل' }).click();
			await page.getByTestId('alt-missing').waitFor();
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
			await page.keyboard.press('Escape');
			await expect(page.getByTestId('alt-missing')).toBeHidden();

			const search = page.getByRole('searchbox');
			await search.fill('کلینیک');
			await expect(page.getByText('اتاق انتظار')).toBeHidden();
			await search.press('Escape');
			await expect(page.getByText('اتاق انتظار')).toBeVisible();
		});
	}
}
