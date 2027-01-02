import { faDigits } from '$lib/components/digits';

export const DAFTAR = {
	nav: 'Site data',
	title: 'Site data',
	intro: 'All the data of this site, table by table. Personal data is masked, and viewing or exporting it is logged.',
	findTable: 'Find a table',
	business: 'Business data',
	businessHint: 'Content, customers, sales and files. Editing happens from each section\'s own page.',
	technical: 'Technical details',
	technicalHint: (n: number) => `${faDigits(n)} system tables: database versions, the activity log, the message queue, assistant jobs and the like. Read-only.`,
	technicalName: 'Technical name',
	noBusiness: 'There is no business data yet.',
	noTables: 'No table with that name was found.',
	openTable: (title: string) => `Open ${title}`,
	classes: {
		entity: 'Business data',
		infrastructure: 'Infrastructure',
		personal: 'Personal data'
	} as Record<string, string>,
	classHints: {
		entity: 'Edited through the system\'s own commands.',
		infrastructure: 'Read-only.',
		personal: 'Read-only; the columns are masked.'
	} as Record<string, string>,
	rows: (n: number | null) => (n === null ? 'Row count unknown' : `${faDigits(n.toLocaleString('en-US'))} rows`),
	editable: 'Editable',
	readOnly: 'Read-only',
	ownerScreen: 'Edit on its own page',
	back: 'All tables',
	export: 'CSV export',
	exporting: 'Building the export',
	exported: 'The export file is ready and this action was logged.',
	exportHint: 'The export has the same columns, filters and search as the current view, and personal data is visible in it.',
	tableNotFound: 'This table was not found.',
	query: {
		nav: 'Query',
		title: 'Read-only query',
		intro:
			'Only SELECT, WITH and EXPLAIN. At most 2 seconds and at most 1,000 rows. Personal data is not masked here; the text of every query is logged without its values.',
		sql: 'Query text',
		sqlHint: 'Ctrl+Enter also runs it.',
		run: 'Run',
		results: 'Query result',
		summary: (rows: number, ms: number) => `${faDigits(rows.toLocaleString('en-US'))} rows in ${faDigits(ms.toLocaleString('en-US'))} ms`,
		truncated: 'The result had more than 1,000 rows; only the first 1,000 are shown.',
		event: (seq: number) => `Logged as event number ${faDigits(seq)}`,
		empty: 'The query text is empty.',
		noRows: 'The query returned no rows.'
	},
	forbidden: 'No access',
	forbiddenText: 'This section is only for people who have permission.'
};

export const TABLES = {
	_sqlx_migrations: { title: 'Database versions', text: 'The database structure changes that have been applied to this site.' },
	users: { title: 'Users', text: 'Accounts that can sign in to the dashboard.' },
	sessions: { title: 'Sign-in sessions', text: 'Devices currently signed in to the dashboard.' },
	roles: { title: 'Roles', text: 'The roles and the permissions of each.' },
	user_roles: { title: 'User roles', text: 'Which role each user has.' },
	settings: { title: 'Settings', text: 'The saved values of each settings group.' },
	revisions: { title: 'Content versions', text: 'The edit history of pages, posts and other items.' },
	event_log: { title: 'Event ledger', text: 'The chain of system events, each signed with the one before it.' },
	site_modules: { title: 'Site sections', text: 'The sections that have been turned on or off.' },
	outbox: { title: 'Message queue', text: 'SMS and Bale messages waiting to be sent.' },
	notify_link_codes: { title: 'Bale link codes', text: 'One-time codes for connecting Bale.' },
	changeset: { title: 'Assistant proposals', text: 'Changes the assistant proposed, and the decision on each.' },
	agent_message: { title: 'Assistant conversations', text: 'Messages exchanged with the assistant.' },
	heartbeat: { title: 'System heartbeat', text: 'A sign that the service is alive.' },
	wallet: { title: 'Wallet', text: 'This site\'s wallet balance.' },
	wallet_hold: { title: 'Held amounts', text: 'Amounts set aside for jobs in progress.' },
	ledger_entry: { title: 'Ledger', text: 'Every deposit and charge on the wallet.' },
	wallet_price_list: { title: 'Price list', text: 'The price of each paid capability.' },
	payment_intent: { title: 'Payments', text: 'Payments that were started, and their outcome.' },
	pageview_daily: { title: 'Daily views (legacy)', text: 'View stats from before "Visitor stats".' },
	visit_session: { title: 'Visit sessions', text: 'Anonymous visitor sessions.' },
	visit_daily: { title: 'Daily visits', text: 'The visit total of each day.' },
	visit_daily_page: { title: 'Daily page visits', text: 'Visits to each page on each day.' },
	visit_daily_source: { title: 'Daily sources', text: 'Where visitors came from, each day.' },
	visit_daily_dim: { title: 'Daily devices', text: 'Device, operating system and browser, each day.' },
	visit_daily_place: { title: 'Daily places', text: 'The province and city of visitors, each day.' },
	visit_daily_click: { title: 'Daily clicks', text: 'Clicks on links and buttons, each day.' },
	visit_daily_flow: { title: 'Daily paths', text: 'How visitors moved between pages, each day.' },
	end_user: { title: 'Site users', text: 'Customers who have an account on the site with their mobile number.' },
	end_user_session: { title: 'Site user sessions', text: 'Devices that site users signed in with.' },
	end_user_code: { title: 'Site user sign-in codes', text: 'One-time codes sent by SMS for signing in.' },
	plan: { title: 'Plans', text: 'The plans and packages the site sells.' },
	plan_purchase: { title: 'Purchases', text: 'Plan purchases and the payment status of each.' },
	entitlement: { title: 'Purchased access', text: 'Which plan each site user has access to, and until when.' },
	storage_object: { title: 'Files', text: 'Uploaded files and images.' },
	storage_quota: { title: 'File space quota', text: 'The file space limit of each file owner.' },
	storage_share: { title: 'File share links', text: 'Download links that were made, and the deadline of each.' },
	storage_variant: { title: 'Image sizes', text: 'The resized copies of each image for the site and for previews.' },
	ai_invocation: { title: 'AI requests', text: 'Each time the assistant used an AI model, with its cost.' },
	bot_turn: { title: 'Bale chat turns', text: 'Messages received from Bale and the assistant\'s reply to each.' },
	chat_link: { title: 'Linked Bale accounts', text: 'Bale accounts that are connected to the dashboard.' },
	chat_link_code: { title: 'Bale linking codes', text: 'One-time codes for linking a Bale account.' }
};


export const PROBLEMS = {
	'data.table_not_found': 'This table was not found.',
	'data.row_not_found': 'This row was not found; it may have been deleted.',
	'data.forbidden': 'You do not have permission to see this data.',
	'data.query_join': 'Write the join condition with ON, as in ON a.x = b.x',
	'data.query_rejected': 'Only a read-only query (SELECT, WITH or EXPLAIN) is accepted.',
	'data.query_timeout': 'The query took longer than 2 seconds and was stopped. Make it narrower.',
	'data.query_failed': 'The query did not run. Check the table and column names.'
};
