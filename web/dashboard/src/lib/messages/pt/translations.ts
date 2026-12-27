export const TRANSLATIONS = {
	nav: 'Traduções',
	title: 'Tradução do site',
	intro:
		'Veja o texto de cada página ao lado da sua tradução e escreva-a. As traduções ficam em rascunho, ocultas aos visitantes, até as publicar. Traduzir nunca altera o texto original do site.',
	noLanguage: 'Ainda não há um segundo idioma ativado no site.',
	noLanguageText: 'Ative o árabe ou o inglês no ecrã «Idiomas»; depois escreva aqui as traduções.',
	toLanguages: 'Ir para «Idiomas»',
	languages: 'Idioma',
	targets: 'Partes do site',
	siteName: 'Nome e slogan do site',
	chrome: 'Menu e rodapé',
	footer: 'Rodapé em grupos',
	page: (title: string) => `Página: ${title}`,
	post: (title: string) => `Publicação: ${title}`,
	progress: (done: number, total: number) => `${done} de ${total} traduzidos`,
	base: 'Texto do site',
	translation: 'Tradução',
	save: 'Guardar rascunho',
	saved: 'Tradução guardada.',
	published: 'Publicado',
	publish: 'Publicar',
	publishHint: 'Publicar abre esta página aos visitantes nesse idioma. Todas as partes têm de estar traduzidas.',
	states: { missing: 'Por traduzir', done: 'Traduzido', stale: 'O texto do site mudou', orphan: 'Sem texto de origem' },
	orphans: (n: number) =>
		n === 1
			? '1 tradução antiga cujo texto de origem mudou ou foi removido; não é mostrada.'
			: `${n} traduções antigas cujo texto de origem mudou ou foi removido; não são mostradas.`,
	fields: {
		title: 'Título',
		block: (id: string, prop: string) => `Bloco «${id}» — ${prop}`,
		item: (id: string, list: string, prop: string) => `Bloco «${id}» — ${list}, ${prop}`,
		other: (p: string) => (p === 'body' ? 'Texto' : p)
	},
	empty: 'Esta parte não tem texto para traduzir.',
	errors: {
		'translation.lang_off': 'Este idioma não está ativado no site.',
		'translation.incomplete': 'Traduza todas as partes antes de publicar.',
		'translation.untranslatable': 'Esta página tem blocos de módulos que ainda não podem ser traduzidos; mantenha-a em rascunho.',
		'translation.invalid': 'A tradução não cabe nesta parte da página (por exemplo, é demasiado longa).',
		'translation.unknown_field': 'Esta parte já não existe. Abra a página novamente.'
	}
};
