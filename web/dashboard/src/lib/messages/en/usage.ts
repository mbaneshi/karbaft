export const USAGE = {
	nav: 'Usage report',
	title: 'Usage report',
	freeMode: 'The wallet is not active yet; usage is recorded but nothing is charged.',
	balance: 'Balance',
	held: 'Held',
	available: 'Available',
	holdsTitle: 'Open holds',
	totalsTitle: 'Usage by capability',
	ledgerTitle: 'Ledger',
	capability: 'Capability',
	spent: 'Cost',
	uses: 'Uses',
	quantity: 'Quantity',
	amount: 'Amount',
	kind: 'Type',
	at: 'Time',
	expires: 'Expires',
	note: 'Note',
	empty: 'Nothing here.',
	operatorFallback: 'the service provider',
	pricesTitle: 'Prices',
	pricesHint: (operator: string) => `Prices are set by ${operator} and cannot be changed here.`,
	holdPerCall: 'Hold for each AI request',
	minCharge: 'Minimum charge for a request with no usage report',
	markup: 'Markup on the provider cost',
	model: 'Model',
	per1kIn: 'Per thousand input tokens',
	per1kOut: 'Per thousand output tokens',
	unit: 'Unit',
	perUnit: 'Per unit',
	aiCallsTitle: 'AI requests',
	aiStatus: 'Status',
	aiModel: 'Model',
	aiTokens: 'Tokens (input / output)',
	aiEstimated: 'Estimated cost',
	aiCharge: 'Amount charged',
	aiStatuses: { ok: 'Succeeded', error: 'Error', running: 'Running' },
	aiErrors: {
		auth: 'Provider access error',
		quota: 'Provider usage limit reached',
		unavailable: 'The provider was unavailable',
		insufficient_funds: 'Not enough credit',
		other: 'Other error'
	},
	kinds: {
		topup: 'Top-up',
		hold: 'Hold',
		capture: 'Charge',
		release: 'Release',
		adjust: 'Adjustment'
	},
	capabilities: {
		ai: 'AI',
		sms: 'SMS',
		storage: 'Storage'
	},
	features: {
		aliases: 'Old addresses with content',
		cad: 'Drawings',
		content: 'Content',
		faq: 'Questions and answers',
		fleet: 'Fleet',
		journeys: 'Journeys',
		leads: 'Leads',
		mcp: 'Door for outside agents (MCP)',
		redirects: 'Old addresses',
		seo: 'SEO',
		studio: 'Studio',
		work: 'Tasks'
	},
	otherFeature: 'Another feature',
	units: { '30d': 'one month', '365d': 'one year', message: 'per message' }
};

export const PROBLEMS = {
	'wallet.insufficient_funds': 'The wallet balance is not enough for this. Top up the wallet first.',
	'payment.unavailable': 'The payment gateway is unavailable right now. Try again shortly.'
};
