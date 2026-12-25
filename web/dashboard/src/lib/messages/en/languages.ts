export const LANGUAGES = {
	nav: 'Languages',
	title: 'Site languages',
	intro:
		'Choose the other languages your site is offered in. Once a language is on, write its translations on the "Translations" screen; a page opens in that language when all of it is translated and published.',
	base: 'Main language',
	baseHint: 'The language you write the site in. It cannot be changed here.',
	others: 'Other languages',
	names: { fa: 'Persian', ar: 'Arabic', en: 'English', pt: 'Portuguese' } as Record<string, string>,
	about: {
		ar: 'Arabic pages, right to left, at addresses that start with /ar.',
		en: 'English pages, left to right, at addresses that start with /en.',
		pt: 'Portuguese pages, left to right, at addresses that start with /pt.'
	} as Record<string, string>,
	switched: (name: string, on: boolean) => `${name} was switched ${on ? 'on' : 'off'}.`,
	offHint: 'Switching a language off closes its pages to visitors; its translations are kept.',
	toTranslations: 'Write the translations',
	failed: 'The change was not saved:',
	conflict: 'Someone else changed the languages meanwhile. The screen shows the new state; try again.'
};
