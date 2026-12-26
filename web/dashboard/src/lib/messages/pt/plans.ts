import type { PurchaseStatus } from '$lib/api/plans';

const GB = 1_000_000_000;
const MB = 1_000_000;

function bytes(n: number): string {
	if (n >= GB && n % GB === 0) return `${(n / GB).toLocaleString('pt-PT')} GB`;
	if (n >= MB && n % MB === 0) return `${(n / MB).toLocaleString('pt-PT')} MB`;
	return `${n.toLocaleString('pt-PT')} bytes`;
}

export const PLANS = {
	nav: 'Planos e vendas',
	title: 'Planos e vendas',
	intro: 'Os planos que os utilizadores do site compram, e as respetivas compras. O pagamento é feito através da plataforma Zibal.',
	tabs: { plans: 'Planos', purchases: 'Compras' },
	add: 'Novo plano',
	edit: 'Editar',
	empty: 'Ainda não criou nenhum plano.',
	emptyText: 'Crie um plano para os utilizadores o poderem comprar na página «Planos» do site.',
	active: 'À venda',
	archived: 'Arquivado',
	perDays: (d: number) => `por ${d.toLocaleString('pt-PT')} ${d === 1 ? 'dia' : 'dias'}`,
	publicLink: 'Página de planos no site',
	form: {
		newTitle: 'Novo plano',
		editTitle: 'Editar plano',
		description: 'O preço e as quotas só se alteram para as compras seguintes.',
		name: 'Nome do plano',
		slug: 'Endereço (em inglês)',
		slugHint: 'Letras minúsculas inglesas, dígitos e hífenes; por exemplo pro',
		text: 'Descrição breve',
		price: 'Preço (toman)',
		duration: 'Duração (dias)',
		storage: 'Armazenamento (GB)',
		maxFile: 'Maior ficheiro (MB)',
		shareLinks: 'Ligações de partilha em simultâneo',
		quotaHint: 'Deixe vazio se este plano não tiver essa quota.',
		position: 'Ordem de apresentação',
		active: 'À venda',
		save: 'Guardar',
		cancel: 'Cancelar',
		saved: 'O plano foi guardado.'
	},
	quota: {
		storage_bytes: (n: number) => `Armazenamento: ${bytes(n)}`,
		max_file_bytes: (n: number) => `Maior ficheiro: ${bytes(n)}`,
		share_links: (n: number) => `Ligações de partilha em simultâneo: ${n.toLocaleString('pt-PT')}`
	} as Record<string, (n: number) => string>,
	purchases: {
		paidOnly: 'Só pagas',
		empty: 'Ainda não foi registada nenhuma compra.',
		receipt: 'Recibo',
		subject: 'Utilizador',
		at: 'Data',
		paidAt: 'Pagamento',
		expires: 'Válido até',
		refNumber: 'Número de referência',
		refunded: 'Reembolso',
		more: 'Compras anteriores',
		refund: 'Reembolsar',
		refundTitle: 'Registar um reembolso manual',
		refundText:
			'Devolva o dinheiro fora do sistema (o painel da plataforma de pagamento ou uma transferência para o cartão) e registe-o aqui. Ao registar, o plano do utilizador é cancelado de imediato. Esta ação não pode ser anulada.',
		refundAmount: 'Montante devolvido (toman)',
		refundNote: 'Nota (por exemplo, o número de referência do reembolso)',
		refundSave: 'Registar reembolso',
		refundDone: 'O reembolso foi registado e o plano foi cancelado.'
	},
	status: {
		pending: 'A aguardar pagamento',
		paid: 'Paga',
		failed: 'Falhada',
		expired: 'Expirada',
		refunded: 'Reembolsada'
	} as Record<PurchaseStatus, string>
};

export const PLAN_FIELD_ERRORS = {
	taken: 'Outro plano tem o mesmo endereço.',
	multipleOf: 'O preço tem de ser um número inteiro de toman.',
	minimum: 'Abaixo do mínimo permitido.',
	maximum: 'Acima do máximo permitido.',
	pattern: 'O formato não está correto.',
	maxLength: 'Mais comprido do que o permitido.',
	refunded: 'Esta compra já foi reembolsada.',
	not_paid: 'Só é possível reembolsar uma compra paga.'
};
