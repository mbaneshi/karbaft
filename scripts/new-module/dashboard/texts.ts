import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

export const MODULE_ID = 'toybox';
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
	{
		guides: {
			'/toybox': { why: 'یادداشت‌های آزمایشی.', example: 'یک یادداشت.', steps: ['ببینید', 'بسازید', 'ذخیره کنید'] },
			'/e/toy_note': { why: 'یادداشت‌های آزمایشی.', example: 'یک یادداشت.', steps: ['ببینید', 'بسازید', 'ذخیره کنید'] }
		},
		about: 'ماژول آزمایشی.',
		feature: 'جعبهٔ آزمایش'
	},
	EN,
	PT
);
