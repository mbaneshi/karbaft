import { faDigits } from '$lib/components/digits';

export const FLEET = {
	nav: 'Customer sites',
	title: 'Customer sites',
	intro: 'Each server that hosts customer sites has an agent that reports its status. Here you see the latest report from each server.',
	empty: 'No server has reported yet.',
	emptyText: 'When the first server reports, it will show up here.',
	lastReport: 'Last report',
	lastHealthy: 'Last healthy report',
	silent: 'Silent',
	neverHealthy: 'No healthy report has arrived.',
	noReportYet: 'No report has arrived yet.',
	disk: 'Free disk space',
	diskUnknown: 'Unknown',
	offsiteSent: 'Last off-server upload',
	noSites: 'This server has not reported any site.',
	cols: {
		site: 'Site',
		status: 'Status',
		customer: 'Customer',
		backup: 'Last backup',
		offsite: 'Off-server copy'
	},
	openAdmin: 'Open admin',
	version: 'Version',
	statusUp: 'Ready',
	statusDown: 'Not ready',
	statusUnknown: 'Last known status; the server is silent.',
	unregistered: 'Not registered',
	unregisteredHint: 'The server reported this site, but no customer record is registered for it.',
	register: 'Register customer',
	registerFailed: 'Registering failed. Try again.',
	editRecord: 'Edit record',
	registryError: 'The customer list could not be read; we cannot say which site is unregistered.',
	brands: { karbaft: 'Karbaft', houshkar: 'Houshkar', aiautobiz: 'AIAutoBiz' } as Record<string, string>,
	ready: 'Ready',
	notReady: 'Not ready',
	has: 'Yes',
	hasNot: 'No',
	none: '—',
	errorLabel(kind: string): string | null {
		const http = /^http (\d+)$/.exec(kind);
		if (http) return `Server error ${faDigits(http[1])}`;
		return (
			{
				unreachable: 'Unreachable',
				auth: 'Signature rejected (check the server clock)',
				decode: 'Invalid response',
				mismatch: 'A different server answered',
				stored: 'The stored report could not be read'
			} as Record<string, string>
		)[kind] ?? null;
	}
};

export const REQUESTS = {
	nav: 'Build a demo',
	title: 'Build a demo',
	intro:
		'Build a sample site for a business. A request is not built until you press "Accept"; after it is built, a one-time link for setting a sign-in password is sent by SMS to the business owner.',
	formTitle: 'New request',
	site: 'Site name',
	siteHint: 'Lowercase English letters, digits and hyphens; 3 to 31 characters. The address becomes <name>.<domain>.',
	pack: 'Pack',
	packHint: 'The type of business; the sample site\'s text and layout come from this pack.',
	siteFree: 'This name is free.',
	siteChecks: {
		empty: 'Enter the site name.',
		format: 'Lowercase English letters, digits and hyphens only; start with a letter; 3 to 31 characters.',
		reserved: 'This name is reserved for the system\'s own use.',
		taken: 'This name is already taken or requested.',
		ok: ''
	} as Record<string, string>,
	latinName: 'The business name is in Latin letters; it is usually written in Persian.',
	cityHint: 'Type to find the city; a city that is not in the list is accepted too.',
	otherCity: (q: string) => `"${q}" (another city)`,
	cityRequired: 'Choose the city.',
	businessRequired: 'Enter the business name.',
	businessName: 'Business name',
	city: 'City',
	phone: 'Business owner\'s mobile',
	phoneHint: 'The sign-in link is sent by SMS to this number.',
	host: 'Server',
	noHost: 'No server has been set up yet.',
	consent: 'The business owner agreed to the terms and to being contacted about their site.',
	submit: 'Submit request',
	created: 'The request was saved. Press "Accept" to build it.',
	attachFailed: 'The demo request was saved, but it could not be tied to the sales opportunity. Do not request again; the site is already requested.',
	noZone: 'The demo request was saved, but "domain for new sites" is empty in the control room settings, so the link was not tied to the sales opportunity. Do not request again; the site is already requested.',
	attached: 'The demo tracking link was saved on the sales opportunity.',
	fromOpportunity: 'This request came from a sales opportunity; once saved, the demo address is tied to that opportunity.',
	listTitle: 'Requests',
	empty: 'No request has been made yet.',
	emptyText: 'Use the form above to ask for the first demo.',
	cols: { site: 'Site', business: 'Business', city: 'City', state: 'Status', actions: 'Action' },
	accept: 'Accept',
	suspend: 'Suspend',
	resume: 'Resume',
	accepted: 'Accepted; the server is starting the build.',
	suspended: 'The suspend request was sent.',
	resumed: 'The resume request was sent.',
	failedAt: 'Failed step',
	linkFailedHint: 'The site was built but the sign-in link did not reach the owner.',
	relink: 'Send the sign-in link again',
	relinked: 'A new link is on its way; the old one no longer works.',
	relinkPhone: 'Correct number (if it changed)',
	linkErrors: {
		invalid_recipient: 'The mobile number was not accepted; enter the correct one and send again.',
		quota: 'The SMS credit has run out.',
		auth: 'The SMS service did not accept our key.',
		unavailable: 'The SMS service was not reachable.',
		no_sms: 'No SMS service is set up for the control room.',
		no_zone: 'The domain for new sites is empty in the control room settings.',
		no_token: 'The host returned no link.',
		unsupported: 'This host cannot send a link again yet; it needs an update.',
		refused: 'The host refused the request (the daily limit may be reached).',
		host: 'Making a new link failed on the host.'
	} as Record<string, string>,
	blockedForm: 'Until these are fixed, an accepted request is not built:',
	blockedRow: 'Waiting:',
	blockers: {
		zone: '"Domain for new sites" is empty in the control room settings.',
		sms: 'No SMS provider is switched on for this site, so the setup link cannot reach the business owner.'
	} as Record<string, string>,
	fixZone: 'Set the domain',
	states: {
		requested: 'Waiting for approval',
		accepted: 'Accepted',
		provisioning: 'Being built',
		ready: 'Ready',
		failed: 'Failed',
		link_failed: 'Link not delivered',
		suspending: 'Suspending',
		suspended: 'Suspended',
		resuming: 'Resuming',
		relinking: 'Sending the link again'
	} as Record<string, string>,
	fieldCodes: {
		throttle: 'This number already made a request in the last 24 hours.',
		taken: 'This site name has already been requested.',
		consent: 'A request cannot be made without the business owner\'s consent.',
		phone: 'The mobile number must look like 09xxxxxxxxx.',
		state: 'The current status of this request does not allow this action.',
		relink_limit: 'This site was already sent three new links in the last 24 hours.'
	} as Record<string, string>
};
