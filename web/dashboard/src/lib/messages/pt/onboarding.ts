import type { StepKey } from '$lib/api/onboarding';

export const ONBOARDING = {
	title: 'Primeiros passos com o seu site',
	progress: (n: string, total: string) => `${n} de ${total} concluídos`,
	steps: {
		name: 'Escreva o nome e o slogan do site',
		contact: 'Coloque os dados de contacto no site (a secção «Morada e contacto», com um telefone ou uma morada)',
		logo: 'Adicione o seu logótipo',
		privacy: 'Leia o texto de privacidade e publique-o',
		bale: 'Associe a conversa do Bale para que os pedidos cheguem até si',
		alerts: 'Configure as notificações para que os pedidos cheguem até si',
		phone: 'Adicione o seu número de telemóvel para iniciar sessão com um código por SMS em vez de palavra-passe',
		first_product: 'Adicione o seu primeiro produto',
		first_post: 'Publique a sua primeira publicação no blogue',
		sample_text: 'Substitua o texto de exemplo e leia o que o site diz sobre o seu trabalho',
		booking_hours: 'Verifique os horários e os nomes das marcações',
		permit: 'Antes de dar a morada a alguém: são necessários o seu número da Ordem dos Médicos e a licença de publicidade (com o código QR)',
		food_facts: 'Escreva no site: que pratos não têm carne, em que embalagem vai a comida para levar e se tem terminal de pagamento à mesa',
		craft_facts: 'Escreva no site: se a oficina pode ser visitada e como',
		delivery: 'Configure a entrega e o pagamento para receber encomendas'
	} as Record<StepKey, string>,
	guide: 'Guia em linguagem simples',
	settingsPlaces: { '/settings/site': 'Definições do site', '/settings/chrome': 'Cabeçalho e rodapé' } as Record<string, string>,
	doIt: 'Fazer',
	skip: 'Não preciso disto',
	later: 'Mais tarde',
	finished: 'Todos os primeiros passos estão concluídos. O seu site está pronto.',
	sample: 'Exemplo; verifique',
	review: 'Rever e editar',
	keep: 'Manter assim',
	keepBooking: 'Estão corretos',
	keepPermit: 'Tenho a licença e ela está no site',
	keepFacts: 'Escrito',
	keepPrivacy: 'Li-o; manter assim',
	keepFailed: 'Não foi guardado; tente novamente.',
	closed: 'Concluído',
	open: 'Por concluir'
};
