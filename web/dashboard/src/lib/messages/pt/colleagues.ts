export const COLLEAGUES = {
	home: {
		title: 'Início',
		intro: 'O seu trabalho começa aqui.',
		inbox: 'Caixa de entrada',
		requests: 'Pedidos',
		orders: 'Encomendas',
		appointments: 'Marcações',
		pages: 'Páginas',
		posts: 'Publicações',
		files: 'Imagens e ficheiros'
	},
	nav: 'Colegas',
	title: 'Colegas',
	intro: 'As pessoas que iniciam sessão neste painel. Dê a cada uma apenas o acesso de que o seu trabalho precisa.',
	add: 'Adicionar um colega',
	name: 'Nome de utilizador',
	nameHint: 'O colega inicia sessão com este nome.',
	phone: 'Número de telemóvel',
	phoneHint: 'Por exemplo 912 345 678',
	role: 'Função',
	create: 'Criar e obter a ligação de início de sessão',
	cancel: 'Cancelar',
	close: 'Fechar',
	you: 'A sua conta',
	off: 'Desativado',
	on: 'Ativo',
	switchOff: 'Desativar',
	switchOn: 'Ativar',
	newLink: 'Nova ligação de início de sessão',
	changeRole: 'Alterar função',
	save: 'Guardar',
	saved: 'Guardado.',
	switchedOn: 'Ativado. Dê-lhe uma nova ligação para que possa iniciar sessão.',
	switchedOff: 'Desativado.',
	loadFailed: 'Não foi possível ler a lista de colegas.',
	linkTitle: 'Ligação de início de sessão',
	linkText:
		'Entregue esta ligação ao colega pessoalmente. Funciona uma só vez, durante 72 horas, e não volta a ser mostrada. Com ela, o colega define a sua própria palavra-passe.',
	copy: 'Copiar a ligação',
	copied: 'Copiada.',
	refusals: {
		length: 'De 1 a 40 caracteres.',
		phone: 'Não é um número de telemóvel.',
		taken: 'Outra pessoa já tem este valor.',
		last_owner: 'Um site mantém sempre pelo menos um proprietário ativo.',
		self: 'Ninguém altera o seu próprio acesso.',
		unknown_role: 'Essa função não existe.',
		other: 'Este valor não foi aceite.'
	} as Record<string, string>,
	roles: {
		admin: { label: 'Proprietário', says: 'Vê e faz tudo: definições, páginas, clientes, dinheiro e este ecrã.' },
		secretary: {
			label: 'Secretariado',
			says: 'Vê e altera pedidos, clientes com os respetivos números de telemóvel e marcações, e apenas consulta as encomendas. Não vê definições, páginas nem colegas.'
		},
		orders: { label: 'Gestor de encomendas', says: 'Vê e trata as encomendas da loja e regista o respetivo pagamento. Não vê mais nada.' },
		writer: {
			label: 'Redator',
			says: 'Vê e altera as páginas, as publicações e as imagens do site. Não vê nada sobre clientes.'
		}
	} as Record<string, { label: string; says: string }>,
	offTitle: (name: string) => `Desativar ${name}?`,
	offText:
		'A sessão é terminada de imediato, e as ligações de início de sessão, as chaves do assistente e a conversa Bale associada deixam de funcionar. As propostas que registou continuam na caixa de entrada.',
	offConfirm: 'Desativar',
	alertsTitle: 'Quem recebe agora os alertas do site?',
	alertsNone: 'Não está definido nenhum número de SMS nem conversa Bale para os alertas.',
	alertsSms: 'SMS para',
	alertsBale: 'A conversa Bale associada',
	theirs: (name: string) => `Este é de ${name}.`,
	changeAlerts: 'Alterar também os alertas',
	smsNew: 'Número de SMS para os alertas a partir de agora',
	smsNewHint: 'Deixe vazio para não enviar SMS.',
	stopBale: 'Deixar de enviar para esta conversa Bale'
};
