export const MODULES = {
	nav: 'Site features',
	title: 'Site features',
	intro: 'Switch on each part your business needs; a part that is off leaves the menu and the site, and its data stays.',
	switched: (label: string, on: boolean) => `"${label}" was switched ${on ? 'on' : 'off'}. The menu reloads.`,
	failed: 'The change was not made:',
	auto: 'This part is off automatically because a service it needs is not set up for this site.',
	about: {
		appointments: 'Online booking, working days, doctors or specialists, and services.',
		leads: 'Messages and requests visitors send from your site forms.',
		shop: 'Products, categories and purchase requests.',
		crm: 'Full customer management: businesses, contacts, sales opportunities and the pipeline.',
		faq: 'A separate list of frequently asked questions.',
		knowledge: 'Knowledge sources for the smart assistant.',
		fleet: 'Control room: customer sites and site requests.'
	}
};
