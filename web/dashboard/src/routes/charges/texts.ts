import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/charges/module.toml`). */
export const MODULE_ID = 'charges';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/charges': { why: 'اجاره و شارژ هر ماه: چه کسی باید بدهد، چه کسی داده و چه کسی هنوز بدهکار است.', example: 'واحد ۳ اجاره را کارت‌به‌کارت کرده و شما «پرداخت شد» را می‌زنید.', steps: ['ساختمان، واحد، مستأجر و قرارداد را بسازید', '«ماه تازه» را ببینید و ثبت کنید', 'پرداخت‌ها را ثبت کنید و به بدهکاران یادآوری بفرستید'] }
	},
	about: 'اجاره و شارژ هر ساختمان: چه کسی باید بدهد، چه کسی داده و چه کسی هنوز بدهکار است.',
	feature: 'اجاره و شارژ'
},
EN,
PT
);
