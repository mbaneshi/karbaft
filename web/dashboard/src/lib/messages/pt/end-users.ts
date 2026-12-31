export const END_USERS = {
	nav: 'Utilizadores do site',
	title: 'Utilizadores do site',
	intro:
		'Pessoas que iniciaram sessão no site com um código por SMS. Os números de telemóvel estão ocultos para proteger a privacidade; para encontrar alguém, escreva o número completo ou os últimos quatro dígitos.',
	total: { one: '{n} utilizador', other: '{n} utilizadores' },
	table: 'Lista de utilizadores do site',
	search: 'Pesquisar por número de telemóvel',
	searchHint: 'O número completo (09121234567) ou só os últimos quatro dígitos (4567)',
	find: 'Procurar',
	clear: 'Todos',
	notFound: 'Nenhum utilizador tem este número.',
	notFoundLast4: 'Nenhum número de utilizador termina com estes quatro dígitos.',
	last4Note: {
		one: '{n} utilizador tem um número que termina com estes quatro dígitos. O resto do número não é mostrado; para eliminar a conta de alguém, escreva o número completo.',
		other: '{n} utilizadores têm números que terminam com estes quatro dígitos. O resto do número não é mostrado; para eliminar a conta de alguém, escreva o número completo.'
	},
	empty: 'Ainda ninguém iniciou sessão no site.',
	emptyText: 'Os visitantes indicam o número de telemóvel na página de início de sessão do site, recebem um código por SMS e aparecem aqui depois de iniciarem sessão.',
	signInLink: 'Ver a página de início de sessão do site',
	offTitle: 'O início de sessão por SMS ainda não está ativado.',
	offText:
		'Por isso ainda ninguém pode entrar no site e esta lista está vazia. Depois de ativado, os visitantes indicam o número de telemóvel na página de início de sessão do site (endereço ⁦/u/sign‑in⁩), recebem um código por SMS e aparecem aqui.',
	noSmsTitle: 'O serviço de SMS ainda não está ligado.',
	noSmsText:
		'A página de início de sessão do site (endereço ⁦/u/sign‑in⁩) existe, mas sem SMS nenhum código de início de sessão chega a ninguém; por isso ainda ninguém pode entrar e esta lista está vazia.',
	howToConnect: 'Para já, {operator} ativa o início de sessão e liga o SMS. Mais tarde será adicionada ao painel uma página «Ligações» para isto.',
	operatorFallback: 'o fornecedor do serviço',
	columns: {
		id: 'ID',
		phone: 'Número de telemóvel',
		created_at: 'Membro desde',
		last_seen_at: 'Último início de sessão',
		sessions: 'Sessões ativas'
	},
	erase: 'Eliminar conta',
	eraseTitle: 'Eliminar esta conta?',
	eraseText:
		'A conta deste utilizador, as sessões ativas e qualquer código de início de sessão em vigor são eliminados e não podem ser recuperados. A ação fica registada no registo de eventos em seu nome.',
	eraseConfirm: 'Eliminar',
	cancel: 'Cancelar',
	erased: 'Conta eliminada.'
};

export const PROBLEMS = {};
