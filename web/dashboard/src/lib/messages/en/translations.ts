export const TRANSLATIONS = {
	nav: 'Translations',
	title: 'Site translation',
	intro:
		"See each page's text beside its translation and write it. Translations stay drafts, hidden from visitors, until you publish them. Translating never changes the Persian text of the site.",
	noLanguage: 'No second language is switched on for the site yet.',
	noLanguageText: 'Switch on Arabic or English on the "Languages" screen; then write the translations here.',
	toLanguages: 'Go to "Languages"',
	languages: 'Language',
	targets: 'Parts of the site',
	siteName: 'Site name and tagline',
	chrome: 'Menu and footer',
	footer: 'Grouped footer',
	page: (title: string) => `Page: ${title}`,
	post: (title: string) => `Post: ${title}`,
	progress: (done: number, total: number) => `${done} of ${total} translated`,
	base: 'Persian text',
	translation: 'Translation',
	save: 'Save draft',
	saved: 'Translation saved.',
	published: 'Published',
	publish: 'Publish',
	publishHint: 'Publishing opens this page to visitors in that language. Every part must be translated.',
	states: { missing: 'Not translated', done: 'Translated', stale: 'Persian text changed', orphan: 'No source text' },
	orphans: (n: number) => `${n} old translation${n === 1 ? '' : 's'} whose Persian text changed or was removed; not shown.`,
	fields: {
		title: 'Title',
		block: (id: string, prop: string) => `Block "${id}" — ${prop}`,
		item: (id: string, list: string, prop: string) => `Block "${id}" — ${list}, ${prop}`,
		other: (p: string) => (p === 'body' ? 'Text' : p)
	},
	empty: 'This part has no text to translate.',
	errors: {
		'translation.lang_off': 'This language is not switched on for the site.',
		'translation.incomplete': 'Translate every part before publishing.',
		'translation.untranslatable': 'This page has module blocks that cannot be translated yet; keep it as a draft.',
		'translation.invalid': 'The translation does not fit this part of the page (for example it is too long).',
		'translation.unknown_field': 'This part no longer exists. Open the page again.'
	}
};
