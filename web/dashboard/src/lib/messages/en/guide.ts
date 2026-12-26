export const GUIDE = {
	nav: 'Guide',
	title: 'Guide',
	description: 'Things worth knowing about your site. Two minutes each.',
	yours: 'Your part',
	ours: (brand: string) => (brand ? `${brand}'s part` : 'Our part'),
	words: 'Words you will hear',
	steps: 'Steps',
	goTo: (label: string) => `Go to ${label}`,
	notFound: 'This lesson was not found',
	back: 'Back to the guide',
	whatIsThis: 'What is this?',
	helpLabel: 'Guide:',
	hintLabel: (short: string) => `Guide: ${short}`,
	currentAddress: 'Your site address now:'
};
