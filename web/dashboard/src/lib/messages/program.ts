import { bilingual } from '$lib/i18n';
import { PROGRAM as EN_PROGRAM } from './en/program';
import { PROGRAM as PT_PROGRAM } from './pt/program';

/** The open page is older than the program that answers it. */
export const PROGRAM = bilingual(
	{
		changed: 'برنامه تازه شده است؛ صفحه را تازه کنید.',
		load: 'تازه کردن صفحه'
	},
	EN_PROGRAM,
	PT_PROGRAM
);
