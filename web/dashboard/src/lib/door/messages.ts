import { bilingual } from '$lib/i18n';

/** The window's own words; the preview's text comes from the command. */
export const DOOR = bilingual(
	{
		to: 'می‌رود به:',
		when: 'کِی:',
		now: 'همین حالا',
		text: 'همین متن:',
		earlier: 'دفعهٔ پیش:',
		reading: 'در حال خواندن آنچه فرستاده می‌شود',
		changed: 'آنچه فرستاده می‌شود عوض شده است. دوباره بخوانید و تأیید کنید.'
	},
	{
		to: 'It goes to:',
		when: 'When:',
		now: 'Now',
		text: 'This text:',
		earlier: 'Last time:',
		reading: 'Reading what will be sent',
		changed: 'What would be sent has changed. Read it again and confirm.'
	},
	{
		to: 'Vai para:',
		when: 'Quando:',
		now: 'Agora',
		text: 'Este texto:',
		earlier: 'Da última vez:',
		reading: 'A ler o que será enviado',
		changed: 'O que seria enviado mudou. Leia de novo e confirme.'
	}
);
