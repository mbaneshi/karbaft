export const GUIDE = {
	nav: 'Guia',
	title: 'Guia',
	description: 'Coisas que vale a pena saber sobre o seu site. Dois minutos cada.',
	yours: 'A sua parte',
	ours: (brand: string) => (brand ? `A parte da ${brand}` : 'A nossa parte'),
	words: 'Palavras que vai ouvir',
	steps: 'Passos',
	goTo: (label: string) => `Ir para ${label}`,
	notFound: 'Esta lição não foi encontrada',
	back: 'Voltar ao guia',
	whatIsThis: 'O que é isto?',
	helpLabel: 'Guia:',
	hintLabel: (short: string) => `Guia: ${short}`,
	currentAddress: 'O endereço atual do seu site:'
};
