export const MODULES = {
	nav: 'Site features',
	title: 'Site features',
	intro: 'Switch on each part your business needs; a part that is off leaves the menu and the site, and its data stays.',
	switched: (label: string, on: boolean) => `"${label}" was switched ${on ? 'on' : 'off'}. The menu reloads.`,
	failed: 'The change was not made:',
	auto: 'This part is off automatically because a service it needs is not set up for this site.',
	fresh: 'New, and off: this part arrived with an update. Switch it on when you want it.',
	locked: (label: string, about: string | undefined) =>
		`"${label}"${about ? ` covers ${about.replace(/\.$/, '').toLowerCase()} and` : ''} opens when you choose "Activate" and pay from the site wallet; your data stays.`,
	lockedNav: (label: string) => `${label} (locked)`,
	endedNav: (label: string) => `${label} (ended)`,
	ended: (label: string, date: string) =>
		`Your access to "${label}" ended on ${date}. Your data stays and you can read it; renew to change it.`,
	yes: 'Yes',
	no: 'No',
	until: (label: string, date: string) => `Access to "${label}" runs until ${date}.`,
	cannotRenew: 'It cannot be renewed here at the moment.',
	view: (label: string) => `View ${label}`,
	readOnlyEnded: 'The subscription for this feature has ended. You can read your data; renew to change it.',
	readOnlyLocked: 'This feature is not active. You can read your data; activate it to change it.',
	waits: (label: string) => `Waits for "${label}": visitors do not see this part until that one is activated.`,
	unlock: 'Activate',
	ending: (label: string, date: string) => `Access to "${label}" ends on ${date}; renewing starts the next period from that date.`,
	renew: 'Renew',
	priceChanged: 'The price has changed; please look again.',
	offer: (rial: number, days: number) => `${rial.toLocaleString('en-US')} rial for ${days} days`,
	balance: (rial: number) => `Wallet balance: ${rial.toLocaleString('en-US')} rial`,
	confirm: 'Pay from the wallet',
	missing: (rial: number) => `Short by ${rial.toLocaleString('en-US')} rial`,
	topup: 'Add wallet credit',
	minTopup: (rial: number) =>
		`The smallest top-up is ${rial.toLocaleString('en-US')} rial, so that is filled in; the rest stays in the wallet.`,
	maxTopup: (rial: number) =>
		`One payment takes at most ${rial.toLocaleString('en-US')} rial, so that is filled in; top up again for the rest.`,
	noTopupRight: 'Your account may not add wallet credit; ask the site manager.',
	needs: {
		appointments: 'Before visitors can book, you need to enter a branch, a service, a doctor or specialist and the working hours.',
		shop: 'Before visitors can use the store, you need to enter and publish at least one category and one product.'
	},
	notLoaded:
		'The licence list is not loaded on this site yet and cannot be entered from the panel; activation opens once the technical operator loads it.',
	noOffer: 'The terms could not be read. Try again shortly.',
	about: {
		appointments: 'Online booking, working days, doctors or specialists, and services.',
		leads: 'Messages and requests visitors send from your site forms.',
		shop: 'Products, categories and purchase requests.',
		crm: 'Full customer management: businesses, contacts, sales opportunities and the pipeline.',
		faq: 'A separate list of frequently asked questions.',
		knowledge: 'Knowledge sources for the smart assistant.',
		fleet: 'Control room: customer sites and site requests.',
		licenses: 'A reference list of licence types shown on the site; read-only, not edited from the panel.',
		journeys: 'Step-by-step paths that guide a visitor from where they start to what they want.',
		studio: 'Make a poster, slides, a short video or audio from one simple document.',
		seo: 'The title, description and main address of each page for search engines, and site verification tags.',
		redirects: 'Sends old site addresses to the new one so old links keep working.',
		aliases: 'Lets old addresses answer with the content of the new page, with no move.',
		work: 'Things to do: what, by when, who does it, and which request or booking it is about.'
	}
};
