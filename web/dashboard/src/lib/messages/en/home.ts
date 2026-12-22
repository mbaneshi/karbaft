export const HOME = {
	more: (n: number) => `and ${n} more`,
	hostOk: 'Healthy',
	hostNoReport: 'No report',
	siteUnknown: 'Unknown',
	sites: (n: number) => (n === 1 ? '1 site' : `${n} sites`),
	sitesDown: (n: number, down: number) => `${n === 1 ? '1 site' : `${n} sites`}, ${down} not ready`,
	spent: 'Spent so far',
	uses: (n: number) => (n === 1 ? '1 use' : `${n} uses`)
};
