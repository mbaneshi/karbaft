export const BRIEF = {
	title: "Today's brief",
	quiet: 'Nothing is waiting for you today.',
	proposal: 'One suggestion for you',
	to: { sms: 'SMS to', bale: 'Bale message to' },
	why: {
		lead: (days: string) => `Unanswered for ${days} day(s)`,
		tomorrow: 'It is tomorrow and not approved yet',
		today: 'It is today and not approved yet',
		offer: 'Opened your price offer and has not answered'
	},
	approveBooking: 'Approve the booking',
	edit: 'Edit the text',
	others: (n: string) => `And ${n} more in the approvals inbox`,
	done: { sent: 'Sent', set_aside: 'Set aside' }
};
