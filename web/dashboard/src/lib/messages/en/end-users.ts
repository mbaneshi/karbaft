export const END_USERS = {
	nav: 'Site users',
	title: 'Site users',
	intro:
		'People who signed in to the site with an SMS code. Mobile numbers are hidden to protect privacy; to find someone, type their full number or the last four digits.',
	total: { one: '{n} user', other: '{n} users' },
	table: 'List of site users',
	search: 'Search by mobile number',
	searchHint: 'The full number (09121234567) or just the last four digits (4567)',
	find: 'Find',
	clear: 'All',
	notFound: 'No user has this number.',
	notFoundLast4: 'No user number ends with these four digits.',
	last4Note: {
		one: "{n} user has a number that ends with these four digits. The rest of the number is not shown; to erase someone's account, type their full number.",
		other: "{n} users have numbers that end with these four digits. The rest of the number is not shown; to erase someone's account, type their full number."
	},
	empty: 'Nobody has signed in to the site yet.',
	emptyText: 'Visitors give their mobile number on the site sign-in page, get an SMS code and appear here after signing in.',
	signInLink: 'See the site sign-in page',
	offTitle: 'Sign-in by SMS is not switched on yet.',
	offText:
		'So nobody can join the site yet and this list is empty. Once it is on, visitors give their mobile number on the site sign-in page (address ⁦/u/sign‑in⁩), get an SMS code and appear here.',
	noSmsTitle: 'The SMS service is not connected yet.',
	noSmsText:
		'The site sign-in page (address ⁦/u/sign‑in⁩) exists, but without SMS no sign-in code reaches anyone; so nobody can join yet and this list is empty.',
	howToConnect: 'For now, {operator} switches on sign-in and connects SMS. A "Connections" page for this will be added to the dashboard later.',
	operatorFallback: 'the service provider',
	columns: {
		id: 'ID',
		phone: 'Mobile number',
		created_at: 'Member since',
		last_seen_at: 'Last sign-in',
		sessions: 'Active sign-ins'
	},
	erase: 'Erase account',
	eraseTitle: 'Erase this account?',
	eraseText:
		"This user's account, active sign-ins and any live sign-in code are erased and cannot be restored. The action is recorded in the event log under your name.",
	eraseConfirm: 'Erase',
	cancel: 'Cancel',
	erased: 'Account erased.'
};

export const PROBLEMS = {};
