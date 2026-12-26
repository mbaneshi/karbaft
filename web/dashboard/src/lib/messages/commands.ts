import { bilingual } from '$lib/i18n';
import { COMMANDS as EN_COMMANDS } from './en/commands';
import { COMMANDS as PT_COMMANDS } from './pt/commands';

export const COMMANDS = bilingual({
	open: 'رفتن به صفحه',
	hint: 'رفتن به صفحه (Ctrl+K)',
	placeholder: 'کجا بروم؟ مثلاً «وبلاگ»',
	results: 'صفحه‌ها',
	none: 'صفحه‌ای پیدا نشد.'
} as const, EN_COMMANDS, PT_COMMANDS);
