export const HOME = {
	nav: 'Control room',
	title: 'Control room',
	intro: 'What waits for your decision, the servers and sites, the requests in progress and the wallet, at a glance.',
	refresh: 'Refresh',
	siteStatus: "This site's status",
	notHere: 'This screen is only on the control room, for a person who may see the servers.',
	more: (n: number) => `and ${n} more`,
	hostOk: 'Healthy',
	hostNoReport: 'No report',
	siteUnknown: 'Unknown',
	sites: (n: number) => (n === 1 ? '1 site' : `${n} sites`),
	sitesDown: (n: number, down: number) => `${n === 1 ? '1 site' : `${n} sites`}, ${down} not ready`,
	spent: 'Spent so far',
	uses: (n: number) => (n === 1 ? '1 use' : `${n} uses`)
};
