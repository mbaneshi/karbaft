export const BRIEF = {
	title: 'Resumo de hoje',
	quiet: 'Hoje não há nada à sua espera.',
	proposal: 'Uma sugestão para si',
	to: { sms: 'SMS para', bale: 'Mensagem do Bale para' },
	why: {
		lead: (days: string) => `Sem resposta há ${days} dia(s)`,
		tomorrow: 'É amanhã e ainda não foi aprovada',
		today: 'É hoje e ainda não foi aprovada',
		offer: 'Abriu a sua proposta de preço e ainda não respondeu'
	},
	approveBooking: 'Aprovar a marcação',
	edit: 'Editar o texto',
	others: (n: string) => `E mais ${n} na caixa de aprovações`,
	done: { sent: 'Enviada', set_aside: 'Posta de parte' }
};
