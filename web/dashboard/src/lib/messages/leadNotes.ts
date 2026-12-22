import { bilingual } from '$lib/i18n';
import { LEAD_NOTES as EN_LEAD_NOTES } from './en/leadNotes';

/** Follow-up notes on a request. */
export const LEAD_NOTES = bilingual({
	title: 'پیگیری‌ها',
	label: 'چه شد یا چه قراری گذاشتید',
	add: 'ثبت پیگیری',
	none: 'هنوز پیگیری‌ای ثبت نشده است.'
}, EN_LEAD_NOTES);
