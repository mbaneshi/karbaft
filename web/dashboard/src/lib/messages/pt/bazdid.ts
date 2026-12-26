import type { ClickKind, SourceKind } from '$lib/api/bazdid';

export const BAZDID = {
	nav: 'Estatísticas de visitantes',
	title: 'Estatísticas de visitantes',
	description: 'Quem visita o site, sem cookies e sem guardar o endereço nem os dados do navegador.',
	sections: 'Secções de visitantes',
	section: {
		overview: 'Resumo',
		pages: 'Páginas',
		sources: 'Origens',
		devices: 'Dispositivos',
		places: 'Locais',
		clicks: 'Cliques',
		paths: 'Percursos',
		live: 'Agora'
	},

	range: 'Período',
	rangePicker: 'Período personalizado',
	presets: {
		today: 'Hoje',
		'7d': 'Últimos 7 dias',
		'30d': 'Últimos 30 dias',
		month: 'Este mês',
		custom: 'Personalizado'
	},
	compare: 'Comparar com o período anterior',

	visitors: 'visitante',
	visitorsTitle: 'Visitantes',
	views: 'visualização',
	avgTime: 'Tempo médio na página',
	bounce: 'Taxa de saída imediata',
	entries: 'Entradas',
	exits: 'Saídas',
	sessions: 'sessão',
	sessionsTitle: 'Sessões',
	avgSession: 'Duração média da sessão',
	clicks: 'clique',
	trend: 'Tendência diária',
	trendDesc: 'Visualizações e visitantes por dia',

	page: 'Página',
	source: 'Origem',
	kind: 'Tipo',
	target: 'Destino',
	place: 'Local',
	province: 'Província',
	country: 'País',
	flow: 'Percurso',

	topPages: 'Páginas',
	sourceKinds: 'Tipo de origem',
	sourceHosts: 'Origens',
	deviceClasses: 'Tipo de dispositivo',
	os: 'Sistema operativo',
	browsers: 'Navegador',
	screens: 'Largura do ecrã',
	map: 'Mapa de visitantes',
	mapView: 'Vista do mapa',
	mapWorld: 'Mundo',
	mapIran: 'Irão',
	mapWorldDesc: 'Visitas de cada país; passe o rato sobre um país para ver o número.',
	mapDesc: 'Visitas de dentro do Irão por província; as visitas do estrangeiro aparecem na vista «Mundo» e na lista.',
	mapIranNone: 'Não foram registadas visitas de dentro do Irão neste período.',
	placeNote: 'A linha «província inteira» conta todas as visitas dessa província, e as cidades da província fazem parte do mesmo número.',
	botNote:
		'Os bots e rastreadores conhecidos (como motores de pesquisa e pré-visualizações de ligações) são reconhecidos pelo nome do navegador e ficam fora das estatísticas; os bots que se fazem passar por um navegador normal podem ainda ser contados.',
	placeList: 'Lista de locais',
	clickList: 'Cliques',
	entryPages: 'Páginas de entrada',
	exitPages: 'Páginas de saída',
	flows: 'Percursos comuns',
	flowsDesc: 'Os primeiros quatro passos de cada sessão, a partir da entrada',
	more: (n: string) => `Não são apresentadas mais ${n} linhas.`,

	device: { phone: 'Telemóvel', tablet: 'Tablet', desktop: 'Computador', bot: 'Bot', unknown: 'Desconhecido' } as Record<string, string>,
	osName: {
		android: 'Android',
		ios: 'iOS',
		windows: 'Windows',
		macos: 'Mac',
		linux: 'Linux',
		other: 'Outro'
	} as Record<string, string>,
	browser: {
		chrome: 'Chrome',
		safari: 'Safari',
		firefox: 'Firefox',
		edge: 'Edge',
		samsung: 'Samsung',
		other: 'Outro'
	} as Record<string, string>,
	screen: (bucket: string) => {
		const [a, b] = bucket.split('-');
		return b ? `${a} a ${b} píxeis` : `${a} píxeis ou mais`;
	},
	sourceKind: {
		direct: 'Direto',
		search: 'Pesquisa',
		social: 'Rede social',
		referral: 'Ligação de outro site',
		internal: 'Dentro do site'
	} satisfies Record<SourceKind, string>,
	clickKind: { link: 'Ligação', button: 'Botão', tracked: 'Marcado' } satisfies Record<ClickKind, string>,
	unknownPlace: 'Desconhecido',
	provinceTotal: (name: string) => `Província inteira de ${name}`,
	city: (name: string) => `Cidade de ${name}`,
	direct: 'Visita direta',

	emptyTitle: 'Sem dados neste período',
	emptyWhy:
		'As estatísticas são recolhidas desde o dia em que o registo de visitantes começou neste site. Os visitantes que ativaram «não rastrear» (GPC ou DNT) são contados apenas nos totais de visualizações; o visitante, o percurso e o tempo não são registados.',
	emptyClicks: 'São contados os cliques em ligações, botões e partes marcadas (data-track); ainda não foi registado nenhum clique.',
	emptyPaths: 'Os percursos são construídos a partir de sessões terminadas: uma sessão termina após 30 minutos de inatividade.',
	privacy: 'Sem cookies; o endereço IP e os dados do navegador não são guardados, e os percursos diários são apagados após 30 dias.',
	attribution: 'Dados de localização: DB-IP (IP to City Lite), licenciados CC BY 4.0.',

	liveTitle: 'Visitantes neste momento',
	liveDesc: 'Visitantes vistos nos últimos 5 minutos; atualizado a cada 15 segundos.',
	livePages: 'Páginas abertas',
	liveAt: (t: string) => `Atualizado: ${t}`,
	liveOn: 'Em direto',
	liveOnHint: 'Atualiza sozinho a cada 15 segundos',
	liveOff: 'Em pausa',
	lastVisit: (ago: string) => `Última visita: ${ago}`,
	noVisitYet: 'Ainda não foi registada nenhuma visita.',
	ago: {
		now: 'Agora mesmo',
		minutes: (n: string) => `Há ${n} minutos`,
		hours: (n: string) => `Há ${n} horas`,
		days: (n: string) => `Há ${n} dias`
	},
	livePaused: 'A atualização está em pausa até voltar a este separador.',
	liveNone: 'Não foi visto nenhum visitante nos últimos 5 minutos.',
	liveWhy: 'Os visitantes que ativaram «não rastrear» não aparecem nesta lista.'
};

export const PROBLEMS = {};
