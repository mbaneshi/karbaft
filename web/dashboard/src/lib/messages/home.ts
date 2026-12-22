import { faDigits } from '$lib/components/digits';
import { bilingual } from '$lib/i18n';
import { HOME as EN_HOME } from './en/home';

/** Copy for the operator home (#804) and for the rows its blocks draw. */
export const HOME = bilingual({
	/** Under a list that shows only its first rows: how many more there are. */
	more: (n: number) => `و ${faDigits(n)} مورد دیگر`
}, EN_HOME);
