import { bilingual } from '$lib/i18n';
import { TOYBOX as EN } from './en/messages';
import { TOYBOX as PT } from './pt/messages';

export const TOYBOX = bilingual({ title: 'جعبهٔ آزمایش', empty: 'یادداشت‌های آزمایشی' }, EN, PT);
