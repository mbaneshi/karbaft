export const SETTINGS = {
	save: 'Save',
	saved: 'Saved',
	fixErrors: 'A few fields need fixing; see the message under each one.',
	notFound: 'Settings group not found.',
	conflict: 'These settings were changed elsewhere at the same time. Reload the page.',
	reload: 'Reload',
	pickColor: (label: string) => `Pick ${label}`,
	refusal: (label: string, ratio: string, min: string) =>
		`"${label}" is hard to read on its background (ratio ${ratio}, at least ${min} needed). The nearest readable colour:`,
	useSuggestion: 'Use the suggested colour',
	notifyShop: 'Where word of a new order or request reaches you: a mobile number or Bale.',
	description: {
		site: "The site's name, tagline, logo and icon; what visitors see at the top of the page and in the browser tab.",
		theme: "The site's colours, fonts and overall feel. The preview shows the site's own pages with your choices before you save.",
		brain: "Your business's name, work, hours, services and frequently asked questions. The assistant and the Bale bot answer from this information.",
		chrome: 'The top menu, the button beside it and the footer, on every page of the site.',
		footer: 'Address, phone, opening hours, link groups and social links in the footer.',
		notify: 'Where messages about your site, such as a new lead, reach you.'
	},
	preview: {
		title: 'Preview',
		light: 'Light',
		dark: 'Dark',
		mode: 'Colour mode',
		page: 'Page',
		frame: (page: string) => `Preview of the "${page}" page`,
		loading: 'Building the preview',
		failed: 'The preview could not be built. You can still save your changes.',
		unsaved: 'Not saved yet',
		show: 'Show preview',
		hide: 'Hide preview',
		contrastOk: 'All colours are readable.',
		adjusted: (n: string) => `${n} colour${n === '1' ? ' was' : 's were'} adjusted slightly for readability.`
	},
	header: {
		title: 'Site header',
		hint: 'The top of the home page with these changes, before you save.',
		colors: 'Site colours',
		primary: 'Main colour',
		accent: 'Accent colour',
		colorsFrom: (theme: string) => `The site colours come from the "${theme}" page; go there to change them.`,
		toTheme: (theme: string) => `Go to "${theme}"`
	},
	image: {
		upload: 'Upload image',
		replace: 'Another image',
		remove: 'Remove',
		none: 'None',
		current: (label: string) => `Current ${label}`,
		failed: 'The image could not be uploaded. Try again.',
		saveToApply: 'Press "Save" to apply it to the site.'
	},
	briefChannel: {
		bale: 'Tomorrow’s brief goes to your Bale chat.',
		sms: 'Tomorrow’s brief goes by SMS, without links. A quiet day has no SMS.',
		none: 'Tomorrow’s brief has no channel: the site has neither its own Bale bot with a chat, nor an SMS service with a mobile number.',
		toBale: 'SMS costs money every day; to get it by Bale, link the Bale chat under "Alerts".',
		toNotify: 'Go to "Alerts"'
	},
	official: {
		title: 'Alerts through the official bot',
		body: 'This site has no Bale bot of its own, so no Bale link code is issued here. Site alerts, such as a new lead, are meant to reach you through the official bot, in the same chat you linked to Bale on the "Account" page.',
		soon: 'Sending alerts through the official bot is not active yet; until then, if you enter your mobile number below and the site SMS is set up, alerts reach you by SMS. New requests are always visible in the dashboard too.',
		toAccount: 'Go to "Account"'
	},
	bale: {
		help: 'To get alerts on Bale, get a code and send it to the Bale bot.',
		linked: 'Linked to Bale',
		unlink: 'Unlink',
		getCode: 'Get link code',
		newCode: 'New code',
		sendCode: 'Send this code to the Bale bot:',
		code: 'Link code',
		copy: 'Copy code',
		copied: 'Code copied',
		copyFailed: 'Copy failed; type the code by hand.',
		expiresIn: 'Time left',
		expired: 'The code has expired; get a new one.',
		failed: 'The link code could not be issued. Try again.',
		unlinkHint: 'After unlinking, press "Save" to record the change.'
	}
};
