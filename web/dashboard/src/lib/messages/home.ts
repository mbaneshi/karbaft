import { faDigits } from '$lib/components/digits';
import { bilingual } from '$lib/i18n';
import { HOME as EN_HOME } from './en/home';

/** Copy for the operator home (#804) and for the rows its blocks draw. */
export const HOME = bilingual({
	/** Under a list that shows only its first rows: how many more there are. */
	more: (n: number) => `و ${faDigits(n)} مورد دیگر`,
	/** A host whose last report is healthy and recent. */
	hostOk: 'سالم',
	/** A configured host the control room has not heard from yet. */
	hostNoReport: 'بدون گزارش',
	/** A site whose host is failing or silent: its last known state is only a memory. */
	siteUnknown: 'نامعلوم',
	sites: (n: number) => `${faDigits(n)} سایت`,
	sitesDown: (n: number, down: number) => `${faDigits(n)} سایت، ${faDigits(down)} آماده نیست`,
	/** The third figure of the money block: the sum of what every capability has cost. */
	spent: 'مصرف تا امروز',
	uses: (n: number) => `${faDigits(n)} بار استفاده`
}, EN_HOME);
