import type { StepKey } from '$lib/api/onboarding';

export const ONBOARDING = {
	title: 'Getting started with your site',
	progress: (n: string, total: string) => `${n} of ${total} done`,
	steps: {
		name: 'Write the site name and tagline',
		contact: 'Put contact details on the site (the "Address and contact" section, with a phone or address)',
		logo: 'Add your logo',
		privacy: 'Read the privacy text and publish it',
		bale: 'Link the Bale chat so requests reach you',
		alerts: 'Set up notifications so requests reach you',
		phone: 'Add your mobile number so you can sign in with an SMS code instead of a password',
		first_product: 'Add your first product',
		first_post: 'Publish your first blog post',
		sample_text: 'Replace the sample text, and read what the site says about your work',
		booking_hours: 'Check the booking hours and names',
		permit: 'Before giving the address to anyone: your Medical Council number and its advertising permit (with the QR code) are needed',
		food_facts: 'Write on the site: which dishes have no meat, what takeaway comes in, and whether you have a card reader at the table',
		craft_facts: 'Write on the site: whether the workshop can be visited, and how',
		delivery: 'Set up delivery and payment to take orders'
	} as Record<StepKey, string>,
	guide: 'Plain-language guide',
	/** A settings screen among the places that hold sample text, by its `href`. */
	settingsPlaces: { '/settings/site': 'Site settings', '/settings/chrome': 'Header and footer' } as Record<string, string>,
	doIt: 'Do it',
	skip: "I don't need this",
	later: 'Later',
	finished: 'All getting-started steps are done. Your site is ready.',
	sample: 'Sample; check it',
	review: 'Review and edit',
	keep: 'Keep as is',
	keepBooking: 'They are right',
	keepPermit: 'I have the permit and it is on the site',
	keepFacts: 'Written',
	keepPrivacy: 'I read it; keep as is',
	keepFailed: 'It was not saved; try again.',
	closed: 'Done',
	open: 'Not done'
};
