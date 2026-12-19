import type { ClickKind, SourceKind } from '$lib/api/bazdid';

export const BAZDID = {
	nav: 'Visitor stats',
	title: 'Visitor stats',
	description: 'Who visits the site, with no cookies and no stored address or browser details.',
	sections: 'Visitor sections',
	section: {
		overview: 'Summary',
		pages: 'Pages',
		sources: 'Sources',
		devices: 'Devices',
		places: 'Places',
		clicks: 'Clicks',
		paths: 'Paths',
		live: 'Right now'
	},

	// the range control
	range: 'Range',
	rangePicker: 'Custom range',
	presets: {
		today: 'Today',
		'7d': 'Last 7 days',
		'30d': 'Last 30 days',
		month: 'This month',
		custom: 'Custom'
	},
	compare: 'Compare with the previous period',

	// measures
	visitors: 'visitor',
	visitorsTitle: 'Visitors',
	views: 'view',
	avgTime: 'Average time on page',
	bounce: 'Bounce rate',
	entries: 'Entries',
	exits: 'Exits',
	sessions: 'session',
	sessionsTitle: 'Sessions',
	avgSession: 'Average session length',
	clicks: 'click',
	trend: 'Daily trend',
	trendDesc: 'Views and visitors per day',

	// columns
	page: 'Page',
	source: 'Source',
	kind: 'Type',
	target: 'Target',
	place: 'Place',
	province: 'Province',
	country: 'Country',
	flow: 'Path',

	// panels
	topPages: 'Pages',
	sourceKinds: 'Source type',
	sourceHosts: 'Sources',
	deviceClasses: 'Device type',
	os: 'Operating system',
	browsers: 'Browser',
	screens: 'Screen width',
	map: 'Visitor map',
	mapView: 'Map view',
	mapWorld: 'World',
	mapIran: 'Iran',
	mapWorldDesc: 'Visits from each country; hover a country to see its number.',
	mapDesc: 'Visits from inside Iran by province; visits from abroad appear in the "World" view and in the list.',
	mapIranNone: 'No visits from inside Iran were recorded in this range.',
	placeNote: 'The "whole province" row counts all visits from that province, and the province\'s cities are part of the same number.',
	botNote:
		'Known bots and crawlers (such as search engines and link previews) are recognised by their browser name and left out of the stats; bots that pose as an ordinary browser may still be counted.',
	placeList: 'List of places',
	clickList: 'Clicks',
	entryPages: 'Entry pages',
	exitPages: 'Exit pages',
	flows: 'Common paths',
	flowsDesc: 'The first four steps of each session, starting from the entry',
	more: (n: string) => `${n} more rows are not shown.`,

	// labels for keys
	device: { phone: 'Phone', tablet: 'Tablet', desktop: 'Computer', bot: 'Bot', unknown: 'Unknown' } as Record<string, string>,
	osName: {
		android: 'Android',
		ios: 'iOS',
		windows: 'Windows',
		macos: 'Mac',
		linux: 'Linux',
		other: 'Other'
	} as Record<string, string>,
	browser: {
		chrome: 'Chrome',
		safari: 'Safari',
		firefox: 'Firefox',
		edge: 'Edge',
		samsung: 'Samsung',
		other: 'Other'
	} as Record<string, string>,
	screen: (bucket: string) => {
		const [a, b] = bucket.split('-');
		return b ? `${a} to ${b} pixels` : `${a} pixels and wider`;
	},
	sourceKind: {
		direct: 'Direct',
		search: 'Search',
		social: 'Social network',
		referral: 'Link from another site',
		internal: 'Inside the site'
	} satisfies Record<SourceKind, string>,
	clickKind: { link: 'Link', button: 'Button', tracked: 'Tagged' } satisfies Record<ClickKind, string>,
	unknownPlace: 'Unknown',
	provinceTotal: (name: string) => `Whole province of ${name}`,
	city: (name: string) => `City of ${name}`,
	direct: 'Direct visit',

	// empty states: why a report may be empty
	emptyTitle: 'No data in this range',
	emptyWhy:
		'Stats are collected from the day visitor tracking started on this site. Visitors who turned on "do not track" (GPC or DNT) are counted only in the view totals; their visitor, path and time are not recorded.',
	emptyClicks: 'Clicks on links, buttons and tagged parts (data-track) are counted; no click has been recorded yet.',
	emptyPaths: 'Paths are built from closed sessions: a session closes after 30 minutes of inactivity.',
	privacy: 'No cookies; the IP address and browser details are not stored, and daily paths are erased after 30 days.',
	attribution: 'Location data: DB-IP (IP to City Lite), licensed CC BY 4.0.',

	// live
	liveTitle: 'Visitors right now',
	liveDesc: 'Visitors seen in the last 5 minutes; refreshed every 15 seconds.',
	livePages: 'Open pages',
	liveAt: (t: string) => `Updated: ${t}`,
	liveOn: 'Live',
	liveOnHint: 'Refreshes by itself every 15 seconds',
	liveOff: 'Paused',
	lastVisit: (ago: string) => `Last visit: ${ago}`,
	noVisitYet: 'No visit has been recorded yet.',
	ago: {
		now: 'Just now',
		minutes: (n: string) => `${n} minutes ago`,
		hours: (n: string) => `${n} hours ago`,
		days: (n: string) => `${n} days ago`
	},
	livePaused: 'Refreshing is paused until you return to this tab.',
	liveNone: 'No visitor has been seen in the last 5 minutes.',
	liveWhy: 'Visitors who turned on "do not track" do not appear in this list.'
};

export const PROBLEMS = {};
