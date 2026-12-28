export const USAGE = {
	nav: 'Relatório de utilização',
	title: 'Relatório de utilização',
	freeMode: 'A carteira ainda não está ativa; a utilização é registada, mas nada é cobrado.',
	balance: 'Saldo',
	held: 'Retido',
	available: 'Disponível',
	holdsTitle: 'Retenções em aberto',
	totalsTitle: 'Utilização por funcionalidade',
	ledgerTitle: 'Livro de movimentos',
	capability: 'Funcionalidade',
	spent: 'Custo',
	uses: 'Utilizações',
	quantity: 'Quantidade',
	amount: 'Valor',
	kind: 'Tipo',
	at: 'Hora',
	expires: 'Expira',
	note: 'Nota',
	empty: 'Nada por aqui.',
	operatorFallback: 'o fornecedor do serviço',
	pricesTitle: 'Preços',
	pricesHint: (operator: string) => `Os preços são definidos por ${operator} e não podem ser alterados aqui.`,
	holdPerCall: 'Retenção por cada pedido de IA',
	minCharge: 'Cobrança mínima por um pedido sem relatório de utilização',
	markup: 'Margem sobre o custo do fornecedor',
	model: 'Modelo',
	per1kIn: 'Por mil tokens de entrada',
	per1kOut: 'Por mil tokens de saída',
	unit: 'Unidade',
	perUnit: 'Por unidade',
	aiCallsTitle: 'Pedidos de IA',
	aiStatus: 'Estado',
	aiModel: 'Modelo',
	aiTokens: 'Tokens (entrada / saída)',
	aiEstimated: 'Custo estimado',
	aiCharge: 'Valor cobrado',
	aiStatuses: { ok: 'Concluído', error: 'Erro', running: 'Em curso' },
	aiErrors: {
		auth: 'Erro de acesso ao fornecedor',
		quota: 'Limite de utilização do fornecedor atingido',
		unavailable: 'O fornecedor estava indisponível',
		insufficient_funds: 'Crédito insuficiente',
		other: 'Outro erro'
	},
	kinds: {
		topup: 'Carregamento',
		hold: 'Retenção',
		capture: 'Cobrança',
		release: 'Libertação',
		adjust: 'Ajuste'
	},
	capabilities: {
		ai: 'IA',
		sms: 'SMS',
		storage: 'Armazenamento'
	},
	features: {
		aliases: 'Endereços antigos com conteúdo',
		cad: 'Desenhos',
		content: 'Conteúdo',
		faq: 'Perguntas e respostas',
		fleet: 'Frota',
		journeys: 'Percursos',
		leads: 'Contactos',
		mcp: 'Porta para agentes externos (MCP)',
		redirects: 'Endereços antigos',
		seo: 'SEO',
		studio: 'Estúdio',
		work: 'Tarefas'
	},
	otherFeature: 'Outra funcionalidade',
	units: { '30d': 'um mês', '365d': 'um ano', message: 'por mensagem' }
};

export const PROBLEMS = {
	'wallet.insufficient_funds': 'O saldo da carteira não chega para isto. Carregue primeiro a carteira.',
	'payment.unavailable': 'A plataforma de pagamento não está disponível neste momento. Tente novamente dentro de instantes.'
};
