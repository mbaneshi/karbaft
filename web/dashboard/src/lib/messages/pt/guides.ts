export const GUIDES = {
	'/': { why: 'Uma visão geral do seu trabalho de hoje.', example: 'Chegaram dois pedidos novos e um SMS falhou.', steps: ['Veja os cartões de alerta', 'Toque em cada item', 'Conclua a tarefa logo ali'] },
	'/guide': { why: 'Pequenas lições práticas, dentro deste site.', example: '«Como escrevo a minha primeira publicação».', steps: ['Escolha um tema', 'Leia a lição curta', 'Faça a mesma tarefa'] },
	'/e/page': { why: 'As páginas fixas do site, como «Sobre nós».', example: 'Clínica: uma página «Serviços de implantes».', steps: ['Crie uma página nova', 'Escreva o texto e as secções', 'Publique'] },
	'/e/post': { why: 'Notícias e artigos que atraem visitantes.', example: 'Clínica: «Cuidados após um implante».', steps: ['Crie uma publicação nova', 'Escreva o título e o texto', 'Publique'] },
	'/e/faq_item': { why: 'Perguntas que os clientes fazem muitas vezes.', example: '«O implante dói?» e a sua resposta curta.', steps: ['Escreva a pergunta', 'Dê uma resposta simples', 'Publique'] },
	'/e/lead': { why: 'Pessoas que enviaram um pedido a partir do site.', example: 'A Marta deixou o número para uma consulta de revisão.', steps: ['Abra o pedido novo', 'Ligue-lhes', 'Registe o estado'] },
	'/e/fleet_customer_site': { why: 'Os sites que alojamos para clientes.', example: 'O site de uma clínica num servidor.', steps: ['Registe o site', 'Escreva o domínio', 'Verifique o seu estado'] },
	'/e/fleet_site_request': { why: 'Pedidos para criar um site novo.', example: 'Um pedido à espera de aprovação.', steps: ['Abra o pedido', 'Reveja-o', 'Aprove'] },
	'/channels': { why: 'Conversas por SMS e Bale com os clientes, com a fase real de cada mensagem.', example: 'Envia um SMS a um cliente e vê «Entregue».', steps: ['Inicie uma conversa nova ou abra uma', 'Escreva a mensagem e envie-a', 'Leia a indicação ao lado da mensagem'] },
	'/bazdid': { why: 'Quantas pessoas visitaram o seu site e que páginas viram, sem cookies.', example: 'A maioria das visitas é de telemóveis.', steps: ['Escolha o período', 'Veja as páginas mais visitadas', 'Melhore essas'] },
	'/inbox': { why: 'Tudo o que espera pela sua decisão, num só lugar.', example: 'Uma proposta do assistente para alterar uma página.', steps: ['Leia o item', 'Aprove ou rejeite', 'Abra o ecrã próprio, se precisar'] },
	'/agent': { why: 'Diga por palavras simples que alteração quer.', example: '«Suba a secção de serviços».', steps: ['Escreva o pedido', 'Veja a sugestão', 'Aprove ou rejeite'] },
	'/files': { why: 'As suas fotografias e ficheiros.', example: 'Uma fotografia do consultório para a página inicial.', steps: ['Carregue o ficheiro', 'Encontre-o', 'Use-o numa página'] },
	'/languages': { why: 'As outras línguas em que o seu site é apresentado.', example: 'Ativar o inglês para um cliente estrangeiro.', steps: ['Ative a língua', 'Vá a «Traduções»', 'Escreva a tradução e publique'] },
	'/translations': { why: 'Abre o site também a visitantes noutra língua, sem alterar o texto original.', example: 'O título e o menu da página inicial em inglês.', steps: ['Escolha a língua', 'Escreva a tradução ao lado do texto original', 'Guarde e publique'] },
	'/outbox': { why: 'SMS e mensagens que não foram enviados.', example: 'Um SMS falhado.', steps: ['Veja os que falharam', 'Leia o motivo', 'Envie novamente'] },
	'/daftar': { why: 'Todos os dados do site, tabela a tabela.', example: 'Ver todos os pedidos de um mês.', steps: ['Escolha a tabela', 'Filtre', 'Abra uma linha'] },
	'/modules': { why: 'Ative ou desative as funcionalidades do site.', example: 'Desativar a loja.', steps: ['Encontre a funcionalidade', 'Ative-a ou desative-a', 'Verifique o menu de novo'] },
	'/colleagues': { why: 'As pessoas que trabalham no painel e o que cada uma pode fazer.', example: 'Uma secretária que só vê pedidos e marcações.', steps: ['Adicione o colega', 'Entregue-lhe a ligação de início de sessão', 'Desative-o quando sair'] },
	'/end-users': { why: 'Visitantes que iniciaram sessão no site com um código SMS (não são gestores do painel).', example: 'Um cliente que iniciou sessão com um número de telemóvel.', steps: ['Veja a lista', 'Encontre o utilizador', 'Se o pedir, elimine os seus dados'] },
	'/control': { why: 'Tudo o que precisa de ver para gerir a Karbaft, num só lugar.', example: 'Um pedido de site espera pela sua aceitação e um servidor deixou de responder.', steps: ['Veja primeiro «À espera de decisão»', 'Encontre o servidor ou o site que não está pronto', 'Siga a ligação de cada bloco até ao ecrã completo'] },
	'/overview': { why: 'O estado de saúde, a versão, a cópia de segurança e os serviços deste próprio site.', example: 'A cópia de segurança da noite passada foi feita e o SMS ainda não está ligado.', steps: ['Veja o estado de saúde e a versão', 'Encontre o serviço que não está ligado', 'Toque nele e ligue-o'] },
	'/fleet': { why: 'O estado dos servidores e dos sites dos clientes.', example: 'O disco de um servidor está quase cheio.', steps: ['Veja o servidor', 'Encontre o site que não está pronto', 'Acompanhe o assunto'] },
	'/fleet/requests': { why: 'Criar um site novo para um cliente.', example: 'Uma demonstração para um salão de beleza.', steps: ['Crie o pedido', 'Aprove', 'Envie a ligação de início de sessão'] },
	'/usage': { why: 'Utilização de SMS e de IA.', example: 'O custo de cada SMS e de cada resposta do assistente.', steps: ['Veja o registo', 'Leia a utilização de cada serviço', 'Carregue a carteira, se for preciso'] },
	'/wallet': { why: 'O crédito pré-pago para os serviços.', example: 'Um carregamento para SMS.', steps: ['Veja o saldo', 'Indique o montante', 'Carregue'] },
	'/plans': { why: 'As subscrições que vende aos utilizadores do site.', example: 'Uma subscrição mensal de um curso.', steps: ['Crie um plano', 'Defina o preço', 'Publique'] },
	'/account': { why: 'A sua conta e a palavra-passe.', example: 'Alterar a palavra-passe.', steps: ['Veja os seus dados', 'Defina uma palavra-passe nova', 'Guarde'] },
	'/settings/site': { why: 'O nome, o logótipo e os dados de contacto do site.', example: 'Alterar o logótipo.', steps: ['Defina o nome e o logótipo', 'Escreva os dados de contacto', 'Guarde'] },
	'/settings/theme': { why: 'As cores e o aspeto do site.', example: 'A cor da sua própria marca.', steps: ['Escolha a cor', 'Veja a pré-visualização', 'Guarde'] },
	'/settings/chrome': { why: 'Os menus superior e inferior do site.', example: 'Adicionar «Contactos» ao menu.', steps: ['Adicione a ligação', 'Ordene-as', 'Guarde'] },
	'/settings/brain': { why: 'O que o assistente sabe sobre o seu negócio.', example: 'Serviços, horário de funcionamento e tom.', steps: ['Preencha os dados', 'Guarde', 'Experimente o assistente'] },
	'/settings/notify': { why: 'Para onde vão as notícias de pedidos novos.', example: 'Uma mensagem por cada contacto.', steps: ['Escolha o canal', 'Ligue-o', 'Guarde'] }
};

export const GUIDE_UI = { what: 'O que é esta página?', gotIt: 'Entendi', example: 'Exemplo:' };

export const NOTIFY_SHOP_GUIDE = { why: 'Para onde vão as notícias de encomendas e pedidos novos.', example: 'Uma mensagem no Bale por cada encomenda ou contacto novo.', steps: ['Escolha o canal', 'Ligue-o', 'Guarde'] };
