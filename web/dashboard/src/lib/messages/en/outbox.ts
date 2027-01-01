export const OUTBOX = {
	nav: 'Failed sends',
	title: 'Failed sends',
	intro:
		'SMS the site sends to its users (such as appointment reminders) and messages it sends to your messenger land here if they did not arrive after several tries. "Send again" sends the same message again. Message text is not shown, to protect privacy.',
	total: (n: number) => `${n} failed send${n === 1 ? '' : 's'}`,
	undelivered: (n: number) => `${n} text${n === 1 ? '' : 's'} of the last 7 days sent but not received`,
	notArrived: 'Not received',
	notKnown: 'Not known whether it arrived',
	/** Above "send again" on such a message. */
	askFirst: 'No answer came back, so it may have arrived. Ask first: sent again, it may arrive twice.',
	noResend: 'It is not sent again by itself. If it matters, call.',
	empty: 'There are no failed sends.',
	waitingTitle: 'Nothing has failed for good, but not everything has arrived yet.',
	waiting: (n: string, since: string) => `${n} message(s) not sent yet; they will be tried again (oldest from ${since}).`,
	emptyText: 'If a message does not arrive after several tries, it will show up here.',
	channel: 'Channel',
	recipient: 'Recipient',
	created: 'Logged at',
	failed: 'Last attempt',
	attempts: 'Attempts',
	error: 'Error details',
	reason: 'Reason',
	retry: 'Send again',
	retried: 'The message was put back in the send queue.',
	expired: 'The message text was erased under the retention policy, so it cannot be sent again.',
	channels: {
		bale: 'Bale',
		sms: 'SMS'
	}
};

export const OUTBOX_RETRY_ERRORS = {
	'outbox.not_failed': 'This message is no longer failed.',
	'outbox.body_removed': 'The message text was erased under the retention policy, so it cannot be sent again.',
	'do_not_contact': 'This person asked not to be contacted, so the message is not sent again.',
	'unreadable_no': 'A record can’t be read and may say “do not contact”. Until it is put right, this message is not sent again.'
};
