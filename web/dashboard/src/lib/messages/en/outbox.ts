export const OUTBOX = {
	nav: 'Failed sends',
	title: 'Failed sends',
	intro:
		'SMS the site sends to its users (such as sign-in codes) and Bale messages it sends to you land here if they did not arrive after several tries. "Send again" sends the same message again. Message text is not shown, to protect privacy.',
	total: (n: number) => `${n} failed send${n === 1 ? '' : 's'}`,
	empty: 'All SMS and Bale messages arrived.',
	waitingTitle: 'Nothing has failed for good, but not everything has arrived yet.',
	waiting: (n: string, since: string) => `${n} message(s) not sent yet; they will be tried again (oldest from ${since}).`,
	emptyText: 'If a message does not arrive after several tries, it will show up here.',
	channel: 'Channel',
	recipient: 'Recipient',
	created: 'Logged at',
	failed: 'Last attempt',
	attempts: 'Attempts',
	error: 'Error details',
	stoppedTitle: 'Stopped messages',
	stoppedIntro: 'These messages were not sent on purpose. No send has failed.',
	retry: 'Send again',
	stopped: 'Not sent on purpose; nothing went wrong.',
	retried: 'The message was put back in the send queue.',
	expired: 'The message text was erased under the retention policy, so it cannot be sent again.',
	channels: {
		bale: 'Bale'
	}
};

export const OUTBOX_RETRY_ERRORS = {
	'outbox.stopped': 'This message was stopped on purpose and is not sent.',
	'outbox.not_failed': 'This message is no longer failed.',
	'outbox.body_removed': 'The message text was erased under the retention policy, so it cannot be sent again.'
};
