import { bilingual } from '$lib/i18n';
import { REQUESTS as EN_REQUESTS } from './en/requests';
import { REQUESTS as PT_REQUESTS } from './pt/requests';

/** The new requests on the dashboard home. */
export const REQUESTS = bilingual({
	title: 'درخواست‌های تازه',
	all: 'همهٔ درخواست‌ها'
}, EN_REQUESTS, PT_REQUESTS);
