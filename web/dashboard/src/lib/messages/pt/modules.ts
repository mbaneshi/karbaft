export const MODULES = {
	nav: 'Funcionalidades do site',
	title: 'Funcionalidades do site',
	intro: 'Ative cada parte de que o seu negócio precisa; uma parte desativada sai do menu e do site, e os seus dados mantêm-se.',
	switched: (label: string, on: boolean) => `«${label}» foi ${on ? 'ativado' : 'desativado'}. O menu vai recarregar.`,
	failed: 'A alteração não foi feita:',
	auto: 'Esta parte está desativada automaticamente porque um serviço de que precisa não está configurado neste site.',
	fresh: 'Nova e desativada: esta parte chegou com uma atualização. Ative-a quando quiser.',
	locked: (label: string, about: string | undefined) =>
		`«${label}»${about ? ` abrange ${about.replace(/\.$/, '').toLowerCase()} e` : ''} abre quando escolher «Ativar» e pagar com a carteira do site; os seus dados mantêm-se.`,
	lockedNav: (label: string) => `${label} (bloqueado)`,
	endedNav: (label: string) => `${label} (terminado)`,
	ended: (label: string, date: string) =>
		`O seu acesso a «${label}» terminou em ${date}. Os seus dados mantêm-se e pode lê-los; renove para os alterar.`,
	yes: 'Sim',
	no: 'Não',
	until: (label: string, date: string) => `O acesso a «${label}» é válido até ${date}.`,
	cannotRenew: 'Neste momento não é possível renovar aqui.',
	view: (label: string) => `Ver ${label}`,
	readOnlyEnded: 'A subscrição desta funcionalidade terminou. Pode ler os seus dados; renove para os alterar.',
	readOnlyLocked: 'Esta funcionalidade não está ativa. Pode ler os seus dados; ative-a para os alterar.',
	waits: (label: string) => `Aguarda «${label}»: os visitantes não veem esta parte até que aquela seja ativada.`,
	unlock: 'Ativar',
	ending: (label: string, date: string) => `O acesso a «${label}» termina em ${date}; ao renovar, o novo período começa a contar dessa data.`,
	renew: 'Renovar',
	priceChanged: 'O preço mudou; veja novamente.',
	offer: (rial: number, days: number) => `${rial.toLocaleString('pt-PT')} rial por ${days} dias`,
	balance: (rial: number) => `Saldo da carteira: ${rial.toLocaleString('pt-PT')} rial`,
	confirm: 'Pagar com a carteira',
	missing: (rial: number) => `Faltam ${rial.toLocaleString('pt-PT')} rial`,
	topup: 'Adicionar crédito à carteira',
	minTopup: (rial: number) =>
		`O carregamento mínimo é de ${rial.toLocaleString('pt-PT')} rial, por isso esse valor já está preenchido; o restante fica na carteira.`,
	maxTopup: (rial: number) =>
		`Um pagamento aceita no máximo ${rial.toLocaleString('pt-PT')} rial, por isso esse valor já está preenchido; carregue novamente para o restante.`,
	noTopupRight: 'A sua conta não pode adicionar crédito à carteira; fale com o gestor do site.',
	needs: {
		appointments: 'Antes de os visitantes poderem fazer marcações, tem de indicar uma filial, um serviço, um médico ou especialista e o horário de funcionamento.',
		shop: 'Antes de os visitantes poderem usar a loja, tem de indicar e publicar pelo menos uma categoria e um produto.'
	},
	notLoaded:
		'A lista de licenças ainda não está carregada neste site e não pode ser introduzida a partir do painel; a ativação abre assim que o operador técnico a carregar.',
	noOffer: 'Não foi possível ler as condições. Tente novamente dentro de instantes.',
	about: {
		appointments: 'Marcações online, dias de funcionamento, médicos ou especialistas e serviços.',
		leads: 'Mensagens e pedidos que os visitantes enviam pelos formulários do seu site.',
		shop: 'Produtos, categorias e pedidos de compra.',
		crm: 'Gestão completa de clientes: empresas, contactos, oportunidades de venda e funil.',
		faq: 'Uma lista separada de perguntas frequentes.',
		knowledge: 'Fontes de conhecimento para o assistente inteligente.',
		licenses: 'Lista de referência dos tipos de licença mostrada no site; só de leitura, não se edita no painel.',
		journeys: 'Percursos passo a passo que guiam o visitante do ponto de partida até ao objetivo.',
		studio: 'Cria um cartaz, diapositivos, um vídeo curto ou áudio a partir de um documento simples.',
		seo: 'O título, a descrição e o endereço principal de cada página para os motores de pesquisa, e as etiquetas de verificação do site.',
		redirects: 'Encaminha os endereços antigos do site para o novo, para que as ligações antigas continuem a funcionar.',
		aliases: 'Faz os endereços antigos responder com o conteúdo da página nova, sem redirecionar.',
		work: 'Coisas a fazer: o quê, para quando, quem trata e a que pedido ou marcação se refere.',
		fleet: 'Sala de controlo: sites de clientes e pedidos de sites.'
	}
};
