export const HOME = {
	nav: 'Sala de controlo',
	title: 'Sala de controlo',
	acceptNamed: (site: string) => `Aceitar ${site}`,
	siteRequest: 'Pedido de site, à espera do seu sim',
	acceptTitle: 'Construir este site?',
	acceptText: (site: string) => `Ao aceitar, começa a construção de «${site}» no servidor e o proprietário do negócio recebe por SMS a ligação de acesso.`,
	acceptConfirm: 'Aceitar e construir',
	cancel: 'Cancelar',
	intro: 'O que aguarda a sua decisão, os servidores e os sites, os pedidos em curso e a carteira, de relance.',
	refresh: 'Atualizar',
	siteStatus: 'Estado deste site',
	notHere: 'Este ecrã existe apenas na sala de controlo, para quem pode ver os servidores.',
	more: (n: number) => `e mais ${n}`,
	hostOk: 'Saudável',
	hostNoReport: 'Sem relatório',
	siteUnknown: 'Desconhecido',
	sites: (n: number) => (n === 1 ? '1 site' : `${n} sites`),
	sitesDown: (n: number, down: number) =>
		`${n === 1 ? '1 site' : `${n} sites`}, ${down} ${down === 1 ? 'não está pronto' : 'não estão prontos'}`,
	spent: 'Gasto até agora',
	uses: (n: number) => (n === 1 ? '1 utilização' : `${n} utilizações`),
	// English on purpose until the founder says yes to texts.
	sections: { waiting: 'Waiting for a decision', fleet: 'Servers and sites', requests: 'Requests in progress', money: 'Money and usage' },
	noRequests: 'No request is in progress.',
	noRequestsText: 'Ready and suspended requests are on "Build a demo".',
	// English on purpose until the founder says yes to texts.
	approvals: 'Approvals',
	nothingWaiting: 'Nothing is waiting for your decision.',
	nothingWaitingText: 'When something needs your approval, it shows up here.',
	usageReport: 'Usage report'
};
