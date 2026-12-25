export const LANGUAGES = {
	nav: 'Idiomas',
	title: 'Idiomas do site',
	intro:
		'Escolha os outros idiomas em que o seu site é oferecido. Depois de ativar um idioma, escreva as traduções no ecrã "Traduções"; uma página abre nesse idioma quando estiver toda traduzida e publicada.',
	base: 'Idioma principal',
	baseHint: 'O idioma em que escreve o site. Não pode ser alterado aqui.',
	others: 'Outros idiomas',
	names: { fa: 'Persa', ar: 'Árabe', en: 'Inglês', pt: 'Português' } as Record<string, string>,
	about: {
		ar: 'Páginas em árabe, da direita para a esquerda, em endereços que começam por /ar.',
		en: 'Páginas em inglês, da esquerda para a direita, em endereços que começam por /en.',
		pt: 'Páginas em português, da esquerda para a direita, em endereços que começam por /pt.'
	} as Record<string, string>,
	switched: (name: string, on: boolean) => `${name} foi ${on ? 'ativado' : 'desativado'}.`,
	offHint: 'Desativar um idioma fecha as suas páginas aos visitantes; as traduções são mantidas.',
	toTranslations: 'Escrever as traduções',
	failed: 'A alteração não foi guardada:',
	conflict: 'Entretanto, alguém alterou os idiomas. O ecrã mostra o novo estado; tente novamente.'
};
