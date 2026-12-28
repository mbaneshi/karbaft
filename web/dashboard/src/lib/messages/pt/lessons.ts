import { ltr } from '../../lessons/types';

/** Portuguese (Portugal) twins of the owner lessons in `$lib/lessons/*.ts` (same shape as each Lesson). */

export const website = {
	id: 'website',
	title: 'Como funciona um site?',
	short: 'Site',
	answer: 'O seu site é um conjunto de páginas guardadas num computador sempre ligado, e quem escrever a sua morada vê essas páginas.',
	comparison: 'Como uma loja: o computador é a loja, as páginas são as montras e a morada do site é o letreiro por cima da porta.',
	steps: [
		'Escreve as páginas neste painel e guarda-as.',
		'O computador onde o site funciona guarda as páginas e fica sempre ligado.',
		'Um visitante escreve a morada do site no navegador.',
		'O computador envia-lhe essas páginas e ele vê-as.'
	],
	yours: ['Escrever e alterar o texto e as fotografias das páginas', 'Indicar-nos o nome e a morada da empresa nas definições do site'],
	ours: ['Manter ligado o computador onde o site funciona', 'Fazer cópias de segurança das suas páginas', 'Enviar as páginas a quem escrever a morada'],
	words: [
		{ term: 'Página', meaning: 'Um texto com as suas fotografias, que o visitante vê no seu próprio ecrã.' },
		{ term: 'Morada do site', meaning: 'O que as pessoas escrevem no topo do navegador para chegar ao seu site.' },
		{ term: 'Navegador', meaning: 'O programa que um visitante usa para abrir o site.' }
	],
	screen: { href: '/settings/site', label: 'Definições do site' }
};

export const domain = {
	id: 'domain',
	title: 'O que é um domínio e como se compra?',
	short: 'Domínio',
	answer: 'Um domínio é a morada do seu site, que as pessoas escrevem no navegador; é arrendado por ano e ligado ao seu site.',
	comparison: 'Como o letreiro e a morada de uma loja: é por ele que as pessoas o encontram, e tem de o renovar todos os anos.',
	steps: [
		'Encontra um nome curto e fácil para o seu negócio e vê se está livre ou se alguém já o tem.',
		`Arrenda os domínios ${ltr('.ir')} em seu nome a um vendedor autorizado que represente o IRNIC.`,
		'O domínio é ligado ao computador onde está o site, para que quem o escrever chegue ao seu site.',
		'Renova o domínio antes de terminar o prazo; se não for renovado, o site deixa de abrir nessa morada e outra pessoa pode ficar com ela.'
	],
	yours: ['Escolher o nome do domínio e arrendá-lo em seu nome', 'Renovar o domínio antes de terminar o prazo', 'Se já tiver um domínio próprio, diga-nos'],
	ours: ['Abrir o site na sua morada com um cadeado de segurança, para o navegador o mostrar como seguro'],
	words: [
		{ term: 'Domínio', meaning: 'O nome que as pessoas escrevem no navegador para chegar ao seu site.' },
		{ term: ltr('.ir'), meaning: 'A terminação das moradas de sites iranianos; estes domínios são registados pelo IRNIC.' },
		{ term: 'Renovação', meaning: 'Pagar de novo o arrendamento do domínio antes de terminar o prazo.' }
	]
};

export const payment = {
	id: 'payment',
	title: 'Como funciona o pagamento em linha?',
	short: 'Pagamento',
	answer: 'O cliente paga na página segura do gateway de pagamento, e o gateway comunica o resultado ao seu site.',
	comparison: 'Como o leitor de cartões no balcão: nunca vê o cartão do cliente, só fica a saber se o pagamento foi feito.',
	steps: [
		'O cliente toca em «Comprar e pagar» no site, e o site indica o valor ao gateway de pagamento.',
		'O cliente vai à página do gateway e escreve aí o número do cartão e a palavra-passe, não no seu site.',
		'Depois de pagar, o gateway devolve o cliente ao seu site.',
		'O site pergunta ao gateway se o dinheiro chegou mesmo, pelo mesmo valor, e só então regista o pagamento.'
	],
	yours: [
		'Carregar a carteira da empresa na página da carteira; esse pagamento segue pelo mesmo caminho',
		'Acompanhar o saldo da carteira, porque o custo de coisas como o assistente é retirado dele'
	],
	ours: [
		'Ligar o site ao gateway de pagamento Zibal',
		'Perguntar ao gateway antes de registar qualquer pagamento, para que um pagamento incompleto ou falso não seja registado',
		'Registar cada pagamento apenas uma vez, mesmo que a notícia chegue duas vezes',
		'Acompanhar os pagamentos que ficaram a meio, por exemplo quando o cliente fechou a página'
	],
	words: [
		{ term: 'Gateway de pagamento', meaning: 'A página segura de uma empresa de pagamentos autorizada, onde o cliente introduz o cartão.' },
		{ term: 'Shaparak', meaning: 'O sistema do banco central sob o qual funcionam todos os gateways e leitores de cartões do país.' },
		{ term: 'Carteira', meaning: 'Crédito que coloca antecipadamente, do qual é deduzido o custo do trabalho do site.' }
	],
	screen: { href: '/wallet', label: 'Carteira' }
};

export const sms = {
	id: 'sms',
	title: 'Como funcionam os SMS?',
	short: 'SMS',
	answer: 'O site entrega o texto do SMS a um serviço de SMS, e esse serviço entrega-o ao telemóvel.',
	comparison: 'Como o correio: escreve a carta e os correios levam-na até à porta.',
	steps: [
		'Acontece algo no site que exige um SMS: um cliente quer iniciar sessão com o número de telemóvel (se o início de sessão de clientes estiver ativo), ou chega-lhe uma notícia e escreveu o seu telemóvel na página «Notificações».',
		'O site arruma o número de telefone e constrói o texto do SMS.',
		'O site entrega o número e o texto ao serviço de SMS.',
		'O serviço entrega o SMS ao telemóvel através do operador móvel.'
	],
	yours: [
		'Escrever o seu número de telemóvel na página «Notificações», se quiser que as notícias do site também lhe cheguem por SMS',
		'Dizer-nos se um SMS não chegou a um cliente ou a si'
	],
	ours: [
		'Ligar o site ao serviço de SMS',
		'Enviar o código de início de sessão por SMS, quando o início de sessão por número de telemóvel está ativo',
		'Enviar as suas notícias por SMS, quando há um telemóvel escrito e o serviço de SMS está ligado',
		'O número e o código de início de sessão do cliente não são escritos nos registos técnicos do site',
		'Por agora, o custo dos SMS não é retirado da sua carteira'
	],
	words: [
		{ term: 'Serviço de SMS', meaning: 'Uma empresa que recebe SMS do site e os envia para os telemóveis.' },
		{ term: 'Operador', meaning: 'A empresa móvel, como a Hamrah-e Avval ou a Irancell, que leva o SMS até ao telemóvel.' },
		{ term: 'Código de início de sessão', meaning: 'Alguns dígitos que chegam por SMS para ficar claro que o telemóvel pertence ao cliente.' }
	],
	screen: { href: '/settings/notify', label: 'Notificações' }
};

export const ai = {
	id: 'ai',
	title: 'Como funciona o assistente inteligente?',
	short: 'Assistente',
	answer: 'O assistente envia a sua pergunta, juntamente com os dados da empresa e as páginas do site, a um modelo de IA e traz-lhe a resposta.',
	comparison: 'Como uma secretária nova que só vê os ficheiros que lhe entregar.',
	steps: [
		'No painel, pede algo ao assistente, por exemplo «Escreve uma página sobre os nossos serviços».',
		'Antes do envio, os números de telefone, os e-mails e os números de cartões bancários são retirados do texto e é colocada uma marca no seu lugar.',
		'A pergunta é enviada ao modelo de IA juntamente com os dados da empresa e as páginas de que precisa.',
		'A resposta volta e os números de telefone, e-mails e números de cartões regressam aos seus lugares.',
		'Se o assistente sugerir uma alteração ao site, essa alteração só é feita depois de a aprovar.'
	],
	yours: [
		'Preencher os dados da empresa, para que o assistente escreva corretamente',
		'Ler as sugestões do assistente e aprová-las ou rejeitá-las',
		'Não escrever nomes de pessoas na pergunta; os nomes não são ocultados antes do envio',
		'Manter a carteira carregada'
	],
	ours: [
		'Retirar do texto os números de telefone, os e-mails e os números de cartões bancários antes de o enviar ao modelo',
		'Enviar a pergunta ao modelo e trazer a resposta; se um serviço estiver indisponível e houver outro ligado, tenta-se esse',
		'Registar na carteira da empresa o custo de cada pergunta'
	],
	words: [
		{ term: 'Modelo de IA', meaning: 'Um programa que lê texto e escreve respostas.' },
		{ term: 'Ocultação', meaning: 'Retirar os dados pessoais do texto antes do envio e pôr uma marca no seu lugar.' },
		{ term: 'Sugestão', meaning: 'Uma alteração que o assistente quer fazer ao site e que fica à espera da sua aprovação.' }
	],
	screen: { href: '/settings/brain', label: 'Dados da empresa' }
};

export const ladder = {
	id: 'ladder',
	title: 'O que significam página, secção, bloco e disposição?',
	short: 'Secção e bloco',
	answer: 'Cada página é feita de várias secções, cada secção tem vários blocos, e cada bloco pode ser mostrado com uma disposição diferente.',
	comparison: 'Como um livro: a página é uma folha, as secções são as linhas dessa folha, os blocos são as partes de cada linha (um título, uma fotografia, uma lista) e a disposição é a forma como essa parte está arrumada.',
	steps: [
		'Cria uma página, por exemplo a página inicial da clínica.',
		'Adiciona a primeira secção e coloca nela um bloco «Faixa da página»; é o título grande e o botão de contacto.',
		'Adiciona uma segunda secção para os serviços e coloca nela um bloco «Cartões»; cada serviço é um cartão.',
		'Adiciona uma terceira secção para o contacto e coloca nela o bloco «Morada e contacto».',
		'Se não gostar da forma de um bloco, escolhe outra disposição no mesmo bloco e guarda.'
	],
	yours: ['Criar a página e adicionar as secções', 'Escolher os blocos e escrever o texto e as fotografias de cada bloco', 'Escolher a disposição de cada bloco, se quiser outra forma'],
	ours: ['Mostrar cada bloco com o aspeto e as cores do seu site', 'Manter a página legível em telemóveis e computadores'],
	words: [
		{ term: 'Secção', meaning: 'Uma linha da página; pode escolher a sua cor de fundo em separado e nela ficam vários blocos.' },
		{ term: 'Bloco', meaning: 'Uma parte já pronta, como uma faixa, texto, cartões ou perguntas frequentes; só preenche o texto e a fotografia.' },
		{ term: 'Disposição', meaning: 'A forma como um bloco é apresentado; por exemplo, uma faixa pode ser centrada ou ter a fotografia de um lado.' }
	],
	screen: { href: '/e/page', label: 'Páginas' }
};

export const bands = {
	id: 'bands',
	title: 'Como escolho a cor de fundo de uma secção?',
	short: 'Cor de fundo',
	answer: 'Cada secção tem uma cor de fundo, e mudá-la separa as secções para que a página não pareça uniforme.',
	comparison: 'Como a faixa colorida atrás das prateleiras de uma loja: quando a cor atrás de cada prateleira é diferente, o olhar distingue-as com mais facilidade.',
	steps: [
		'Na secção que quiser, em «Cor de fundo da secção», escolhe uma das cinco opções.',
		'«Igual à página» é a predefinida e mostra a secção sem fundo, da mesma cor da página; para a maioria das secções basta.',
		'«Clara» e «Suave» dão um fundo delicado; use-as para destacar uma secção que vem a seguir, como os serviços ou as perguntas.',
		'«Cor da marca» e «Inversa» fazem uma secção sobressair; só para uma secção importante, como um convite ao contacto, e não mais de uma ou duas vezes numa página.',
		'Veja a pré-visualização; o tema do seu site desenha a cor exata, e os pequenos círculos ao lado de cada opção são apenas uma amostra aproximada.'
	],
	yours: ['Escolher a cor de fundo de cada secção', 'Ver a pré-visualização antes de guardar'],
	ours: ['Desenhar a cor real a partir das cores da marca e do tema do seu site', 'Manter o texto legível sobre qualquer fundo'],
	words: [
		{ term: 'Igual à página', meaning: 'Sem fundo próprio; a secção tem a cor da própria página.' },
		{ term: 'Clara e suave', meaning: 'Dois fundos delicados para separar secções sem ruído.' },
		{ term: 'Cor da marca', meaning: 'Um fundo na cor da sua marca, para dar ênfase.' },
		{ term: 'Inversa', meaning: 'Um fundo oposto ao resto da página, para uma secção que tem de ser vista; o seu texto fica legível em qualquer caso.' }
	],
	screen: { href: '/e/page', label: 'Páginas' }
};

export const blocks = {
	id: 'blocks',
	title: 'Que blocos posso usar?',
	short: 'Blocos',
	answer: 'Os blocos vêm em cinco grupos, e quando adiciona um bloco vê a lista com o mesmo agrupamento.',
	comparison: 'Como uma caixa de peças prontas: cada peça faz o seu trabalho e coloca as peças lado a lado para construir a página.',
	steps: [
		'Introdução: «Faixa da página», o título grande e o botão principal no início da página.',
		'Conteúdo: «Texto», «Cartões», «Imagem e texto», «Serviços e preços», «Perguntas frequentes» e «Últimas publicações» (as publicações novas do blogue).',
		'Imagens: «Imagem» (uma fotografia com legenda), «Galeria» (várias fotografias lado a lado) e «Antes e depois» (duas fotografias para mostrar o resultado do trabalho).',
		'Confiança: «Equipa» (apresenta pessoas com fotografia e função) e «Opiniões de clientes» (frases de clientes satisfeitos).',
		'Contacto e ação: «Horário», «Morada e contacto», «Botões de ação» (telefonar, SMS ou Bale), «Formulário» e «Marcação em linha».'
	],
	yours: ['Escolher o bloco certo para cada secção', 'Preencher o texto e a fotografia de cada bloco', 'Publicar uma fotografia de antes e depois apenas com o consentimento do cliente'],
	ours: ['Mostrar a lista dos blocos do seu site com uma frase curta para cada um', 'Entregar-lhe a mensagem do formulário e receber marcações em linha'],
	words: [
		{ term: 'Cabeçalho do site', meaning: 'O nome do site e o menu no topo de todas as páginas; não vai nas secções de uma página.' },
		{ term: 'Rodapé do site', meaning: 'A nota e as ligações no fim de todas as páginas; também não vai nas secções de uma página.' },
		{ term: 'Topo e fim da página', meaning: 'As definições que fixam o cabeçalho e o rodapé uma só vez para todo o site.' }
	],
	screen: { href: '/settings/chrome', label: 'Topo e fim da página' }
};

export const history = {
	id: 'history',
	title: 'Pré-visualização, histórico e publicação de uma página',
	short: 'Pré-visualização e publicação',
	answer: 'A pré-visualização mostra a página antes de guardar, o histórico guarda as versões guardadas, e «Publicada» decide se um visitante vê a página.',
	comparison: 'Como arranjar uma montra atrás de uma cortina: primeiro vê-la de fora, se correr mal volta à disposição anterior e, quando estiver satisfeito, abre a cortina.',
	steps: [
		'Num ecrã grande, a pré-visualização fica ao lado do formulário e atualiza-se a cada alteração; num ecrã pequeno, o botão «Pré-visualizar» abre-a. Muda a largura com «Telemóvel» e «Computador».',
		'A pré-visualização aparece quando tiver escrito o endereço da página, e não guarda nem publica nada.',
		'Cada vez que prime «Guardar», fica uma versão no «Histórico», com a data e o nome de quem guardou.',
		'«Restaurar», ao lado de uma versão, coloca essa versão no formulário, e nada muda até premir «Guardar»; uma mensagem também diz que ainda não está guardada.',
		'Ative o interruptor «Publicada» e prima guardar para todos verem a página; até lá lê «Rascunho» no topo da página e um visitante não a vê.'
	],
	yours: ['Ver a pré-visualização antes de guardar', 'Restaurar uma versão anterior e premir «Guardar» se a quiser', 'Ativar «Publicada» quando a página estiver pronta'],
	ours: ['Guardar a versão de cada gravação', 'Mostrar a página na pré-visualização com o aspeto do site real'],
	words: [
		{ term: 'Pré-visualização', meaning: 'Ver a página como a vê um visitante, antes de guardar.' },
		{ term: 'Histórico', meaning: 'A lista de versões feitas a cada gravação; a mais recente fica no topo.' },
		{ term: 'Rascunho', meaning: 'Uma página guardada mas ainda não publicada.' }
	],
	screen: { href: '/e/page', label: 'Páginas' }
};

export const moduleBlocks = {
	id: 'moduleBlocks',
	title: 'Porque falta um bloco no meu site?',
	short: 'Blocos adicionais',
	answer: 'Alguns blocos são trazidos por um módulo, e só aparecem na lista de blocos quando esse módulo está ativo no seu site.',
	comparison: 'Como os acessórios de uma máquina: um pincel especial só lá está se tiver comprado essa peça.',
	steps: [
		'Quando adiciona um bloco, olhe para os grupos da lista; o bloco de um módulo vem no seu próprio grupo, como «Produtos da loja» no grupo «Loja».',
		'Se não vir o grupo que quer, o respetivo módulo não está na versão do seu site.',
		'Um bloco de módulo faz o que o módulo faz; por exemplo, o bloco de produtos mostra os produtos publicados da loja com fotografias e preços.',
		'Para ter esse bloco, peça-nos que ativemos o módulo no seu site.'
	],
	yours: ['Ver que grupos há na lista', 'Dizer-nos de que módulo precisa'],
	ours: ['Ativar o módulo no seu site', 'Adicionar o bloco do módulo à lista de blocos'],
	words: [
		{ term: 'Módulo', meaning: 'Um pacote de trabalho já pronto, como a loja ou as marcações, que também pode trazer blocos novos.' },
		{ term: 'Bloco de módulo', meaning: 'Um bloco que só se vê quando o seu módulo está ativo.' }
	]
};

export const price = {
	id: 'price',
	title: 'Como altero um preço?',
	short: 'Preço',
	answer: 'Altere o preço na lista de serviços e guarde.',
	comparison: 'Como uma etiqueta de preço numa loja: cola a nova por cima da antiga.',
	steps: ['Abra «Serviços» no menu lateral.', 'Prima o serviço que quer.', 'Em «Preço (texto)» escreva o que o cliente deve ver e prima «Guardar».', 'Abra o site num telemóvel; se o preço antigo ainda estiver escrito numa página, edite também essa página.'],
	yours: ['Escrever o preço certo e atual'],
	ours: ['Manter a lista de serviços e as respetivas marcações'],
	words: [
		{ term: 'Serviço', meaning: 'Aquilo por que um cliente vem e que pode marcar.' },
		{ term: 'Guardar', meaning: 'Manter a alteração; nada muda até o premir.' }
	],
	screen: { href: '/e/service', label: 'Serviços' }
};

export const hours = {
	id: 'hours',
	title: 'Como altero o horário?',
	short: 'Horário',
	answer: 'Escreva o horário em que aceita marcações nas definições de marcação.',
	comparison: 'Como o cartão de horário numa montra: o cartão tem de estar certo e tem de lá estar.',
	steps: ['No menu lateral, abra as definições avançadas e depois «Definições de marcação».', 'Escreva os dias de abertura com a hora de início e de fim e guarde.', 'Se o horário também estiver escrito numa página ou no rodapé do site, altere-o aí também.'],
	yours: ['Escrever o seu horário real'],
	ours: ['Oferecer horas livres apenas dentro dele'],
	words: [
		{ term: 'Marcação', meaning: 'Receber uma marcação a partir do site.' },
		{ term: 'Rodapé do site', meaning: 'A faixa repetida por baixo de todas as páginas.' }
	],
	screen: { href: '/appointments/settings', label: 'Definições de marcação' }
};

export const photo = {
	id: 'photo',
	title: 'Como altero uma fotografia?',
	short: 'Fotografia',
	answer: 'Edite a página, abra a secção com a fotografia e coloque a nova.',
	comparison: 'Como trocar a imagem numa moldura: a moldura fica.',
	steps: ['Abra «Páginas» e escolha a página com a fotografia.', 'Prima a linha da secção com a fotografia para a abrir.', 'Escolha a nova fotografia e escreva no texto alternativo o que ela mostra.', 'Prima «Guardar» e veja a página num telemóvel.'],
	yours: ['Usar uma fotografia que tem o direito de usar', 'Pedir autorização a quem nela aparece'],
	ours: ['Tornar a fotografia leve para abrir depressa'],
	words: [
		{ term: 'Texto alternativo', meaning: 'Uma frase sobre a fotografia, para quem não a consegue ver.' },
		{ term: 'Secção', meaning: 'Uma parte de uma página, como um texto ou uma fotografia.' }
	],
	screen: { href: '/e/page', label: 'Páginas' }
};

export const closeDay = {
	id: 'closeDay',
	title: 'Como fecho por um dia?',
	short: 'Dia de encerramento',
	answer: 'Guarde o dia em «Dias de encerramento» para que ninguém o marque.',
	comparison: 'Como riscar um dia na agenda de marcações.',
	steps: ['Abra «Dias de encerramento».', 'Escolha o dia e deixe-o como «Encerrado».', 'Prima «Guardar».', 'Se já houver marcações para esse dia, avise pessoalmente essas pessoas.'],
	yours: ['Guardar os dias de encerramento antes de chegarem', 'Avisar as pessoas que já marcaram'],
	ours: ['Não dar nenhuma marcação nova num dia de encerramento'],
	words: [
		{ term: 'Marcação', meaning: 'A hora que um cliente marcou para vir.' },
		{ term: 'Guardar', meaning: 'Escrevê-lo no site.' }
	],
	screen: { href: '/appointments/closed', label: 'Dias de encerramento' }
};

export const rent = {
	id: 'rent',
	needs: 'charges_building',
	title: 'Como registo o primeiro mês de renda e encargos?',
	short: 'Renda e encargos',
	answer: 'Introduz as frações e os contratos uma vez; depois, em cada mês, lança o mês, regista o que foi pago e envia um lembrete a quem deve.',
	comparison: 'Como o livro de contas de um prédio: o que escreveu fica, e um engano corrige-se com uma linha de estorno.',
	steps: [
		'Adicione o prédio e escreva nele como se paga. Depois, em «Rent and charge», secção «Leases», prima «Set up at once» e crie as frações do primeiro número ao último.',
		'Copie de uma folha de cálculo a tabela dos inquilinos e cole-a aí: fração, nome, telemóvel, renda em tomans, início e fim. Corrija as linhas assinaladas e guarde.',
		'Prima «New month», escreva a despesa comum do mês, veja «Preview» e depois prima «Post the month».',
		'Quando o dinheiro chegar, prima «Paid». Para uma parte da dívida, escolha «Part of it» e escreva o valor. Se se enganou, prima «Undo» em poucos segundos; mais tarde, use «Reverse» na conta da fração.',
		'Para quem ainda deve, prima «Remind» e depois «Send». Cada inquilino recebe um lembrete por semana, e nada é enviado à noite.'
	],
	yours: [
		'Introduzir corretamente as rendas e os números',
		'Registar cada pagamento depois de ver o dinheiro chegar',
		'Dizer aos inquilinos que o site guarda o nome e o número deles'
	],
	ours: [
		'Calcular a parte e o saldo de cada fração',
		'Guardar todas as linhas de dinheiro: nada é apagado, um engano é estornado',
		'Enviar um lembrete só quando o pede, se o serviço de SMS estiver ligado'
	],
	words: [
		{ term: 'Encargo comum', meaning: 'A despesa comum do prédio, dividida pelas frações; a parte de uma fração vazia é do proprietário.' },
		{ term: 'Conta', meaning: 'Todos os valores de uma fração: o que devia ter pago e o que pagou.' },
		{ term: 'Estorno', meaning: 'Uma linha que anula outra errada sem a apagar.' }
	],
	screen: { href: '/charges', label: 'Renda e encargos' }
};
