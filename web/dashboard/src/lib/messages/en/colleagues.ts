export const COLLEAGUES = {
	home: {
		title: 'Home',
		intro: 'Your work starts here.',
		inbox: 'Inbox',
		requests: 'Requests',
		orders: 'Orders',
		appointments: 'Appointments',
		pages: 'Pages',
		posts: 'Posts',
		files: 'Pictures and files'
	},
	nav: 'Colleagues',
	title: 'Colleagues',
	intro: 'The people who sign in to this dashboard. Give each only the access their work needs.',
	add: 'Add a colleague',
	name: 'User name',
	nameHint: 'The colleague signs in with this name.',
	phone: 'Mobile number',
	phoneHint: 'Like 09121234567',
	role: 'Role',
	create: 'Create and get the sign-in link',
	cancel: 'Cancel',
	close: 'Close',
	you: 'You',
	off: 'Off',
	on: 'Active',
	switchOff: 'Switch off',
	switchOn: 'Switch on',
	newLink: 'New sign-in link',
	changeRole: 'Change role',
	save: 'Save',
	saved: 'Saved.',
	switchedOn: 'Switched on. Give them a new link so they can sign in.',
	switchedOff: 'Switched off.',
	loadFailed: 'The list of colleagues could not be read.',
	linkTitle: 'Sign-in link',
	linkText:
		'Hand this link to the colleague yourself. It works once, for 72 hours, and is not shown again. They set their own password with it.',
	copy: 'Copy the link',
	copied: 'Copied.',
	refusals: {
		length: '1 to 40 characters.',
		phone: 'Not a mobile number.',
		taken: 'Someone else has this.',
		last_owner: 'A site keeps at least one active owner.',
		self: 'Nobody changes their own access.',
		unknown_role: 'There is no such role.',
		other: 'This value was not accepted.'
	} as Record<string, string>,
	roles: {
		admin: { label: 'Owner', says: 'Sees and does everything: settings, pages, customers, money and this screen.' },
		secretary: {
			label: 'Secretary',
			says: 'Sees and changes requests, customers with their mobile numbers, appointments, and only reads orders. Sees no settings, pages or colleagues.'
		},
		orders: { label: 'Order handler', says: 'Sees and moves the shop’s orders, and records their payment. Sees nothing else.' },
		writer: {
			label: 'Writer',
			says: 'Sees and changes the site’s pages, posts and pictures. Sees nothing about customers.'
		}
	} as Record<string, { label: string; says: string }>,
	offTitle: (name: string) => `Switch off ${name}?`,
	offText:
		'They are signed out at once, and their sign-in links, assistant keys and linked Bale chat stop working. Proposals they filed stay in the inbox.',
	offConfirm: 'Switch off',
	alertsTitle: 'Who receives the site’s alerts now?',
	alertsNone: 'No SMS number or Bale chat is set for alerts.',
	alertsSms: 'SMS to',
	alertsBale: 'The linked Bale chat',
	theirs: (name: string) => `This one is ${name}’s.`,
	changeAlerts: 'Change the alerts too',
	smsNew: 'SMS number for alerts from now on',
	smsNewHint: 'Leave empty to send no SMS.',
	stopBale: 'Stop sending to this Bale chat'
};
