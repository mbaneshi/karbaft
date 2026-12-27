export const SETTINGS = {
	save: 'Guardar',
	saved: 'Guardado',
	fixErrors: 'Alguns campos precisam de correção; veja a mensagem por baixo de cada um.',
	notFound: 'Grupo de definições não encontrado.',
	conflict: 'Estas definições foram alteradas noutro local ao mesmo tempo. Recarregue a página.',
	reload: 'Recarregar',
	pickColor: (label: string) => `Escolher ${label}`,
	refusal: (label: string, ratio: string, min: string) =>
		`«${label}» lê-se mal sobre o fundo (rácio ${ratio}, é preciso pelo menos ${min}). A cor legível mais próxima:`,
	useSuggestion: 'Usar a cor sugerida',
	notifyShop: 'Onde recebe o aviso de uma nova encomenda ou de um novo pedido: um número de telemóvel ou o Bale.',
	description: {
		site: 'O nome, o slogan, o logótipo e o ícone do site; o que os visitantes veem no topo da página e no separador do navegador.',
		theme: 'As cores, os tipos de letra e o aspeto geral do site. A pré-visualização mostra as páginas do próprio site com as suas escolhas antes de guardar.',
		brain: 'O nome do seu negócio, o trabalho, o horário, os serviços e as perguntas frequentes. O assistente e o bot do Bale respondem com base nesta informação.',
		chrome: 'O menu superior, o botão ao lado e o rodapé, em todas as páginas do site.',
		footer: 'Morada, telefone, horário, grupos de ligações e redes sociais no rodapé.',
		notify: 'Onde recebe as mensagens sobre o seu site, como um novo contacto.'
	},
	preview: {
		title: 'Pré-visualização',
		light: 'Claro',
		dark: 'Escuro',
		mode: 'Modo de cor',
		page: 'Página',
		frame: (page: string) => `Pré-visualização da página «${page}»`,
		loading: 'A preparar a pré-visualização',
		failed: 'Não foi possível preparar a pré-visualização. Pode guardar as alterações na mesma.',
		unsaved: 'Ainda não guardado',
		show: 'Mostrar pré-visualização',
		hide: 'Ocultar pré-visualização',
		contrastOk: 'Todas as cores são legíveis.',
		adjusted: (n: string) => `${n} ${n === '1' ? 'cor foi ajustada' : 'cores foram ajustadas'} ligeiramente para melhorar a leitura.`
	},
	header: {
		title: 'Cabeçalho do site',
		hint: 'O topo da página inicial com estas alterações, antes de guardar.',
		colors: 'Cores do site',
		primary: 'Cor principal',
		accent: 'Cor de destaque',
		colorsFrom: (theme: string) => `As cores do site vêm da página «${theme}»; vá lá para as alterar.`,
		toTheme: (theme: string) => `Ir para «${theme}»`
	},
	image: {
		upload: 'Carregar imagem',
		replace: 'Outra imagem',
		remove: 'Remover',
		none: 'Nenhuma',
		current: (label: string) => `${label} atual`,
		failed: 'Não foi possível carregar a imagem. Tente novamente.',
		saveToApply: 'Prima «Guardar» para a aplicar ao site.'
	},
	briefChannel: {
		bale: 'O resumo de amanhã vai para a sua conversa no Bale.',
		sms: 'O resumo de amanhã vai por SMS, sem ligações. Num dia calmo não há SMS.',
		none: 'O resumo de amanhã não tem canal: o site não tem nem um bot próprio do Bale com uma conversa, nem um serviço de SMS com um número de telemóvel.',
		toBale: 'O SMS custa dinheiro todos os dias; para o receber pelo Bale, associe a conversa do Bale em «Alertas».',
		toNotify: 'Ir para «Alertas»'
	},
	official: {
		title: 'Alertas através do bot oficial',
		body: 'Este site não tem um bot próprio do Bale, por isso aqui não é emitido nenhum código de ligação ao Bale. Os alertas do site, como um novo contacto, destinam-se a chegar-lhe através do bot oficial, na mesma conversa que associou ao Bale na página «Conta».',
		soon: 'O envio de alertas através do bot oficial ainda não está ativo; até lá, se indicar abaixo o seu número de telemóvel e o SMS do site estiver configurado, os alertas chegam-lhe por SMS. Os novos pedidos também ficam sempre visíveis no painel.',
		toAccount: 'Ir para «Conta»'
	},
	bale: {
		help: 'Para receber alertas no Bale, obtenha um código e envie-o ao bot do Bale.',
		linked: 'Associado ao Bale',
		unlink: 'Desassociar',
		getCode: 'Obter código de ligação',
		newCode: 'Novo código',
		sendCode: 'Envie este código ao bot do Bale:',
		code: 'Código de ligação',
		copy: 'Copiar código',
		copied: 'Código copiado',
		copyFailed: 'Não foi possível copiar; escreva o código à mão.',
		expiresIn: 'Tempo restante',
		expired: 'O código expirou; obtenha um novo.',
		failed: 'Não foi possível emitir o código de ligação. Tente novamente.',
		unlinkHint: 'Depois de desassociar, prima «Guardar» para registar a alteração.'
	}
};
