export const NOTICES = {
	nav: 'Request notices',
	title: 'Tell your program when a request arrives',
	intro:
		'When a new request arrives, the site tells your program’s address. The notice holds only its kind and number, never a name, phone or message.',
	newTitle: 'New address',
	url: 'Address',
	urlHint: 'An https address on the internet where your program is waiting.',
	eventsTitle: 'What to tell',
	events: {
		'lead.created': 'New contact request',
		'shop_request.created': 'New shop order',
		'booking.created': 'New booking',
		test: 'Test message'
	},
	pick: 'Choose at least one.',
	add: 'Add address',
	secretTitle: 'The signing secret for this address',
	secretOnce: 'Copy it now into your program. It is shown only this once.',
	secret: 'Signing secret',
	copy: 'Copy',
	copied: 'Copied.',
	copyFailed: 'Not copied. Select the text and copy it by hand.',
	done: 'I saved it',
	listTitle: 'Addresses',
	stopped: 'Switched off',
	why: {
		failures: 'The site switched it off after 20 failed calls in a row. To turn it on again, remove it and add it anew.',
		no_access: 'The person who added it may no longer do this. To turn it on again, remove it and add it anew.'
	},
	drop: 'Remove',
	empty: 'No address yet.',
	emptyText: 'To let your program know about requests, add its address.',
	last: 'Last notice',
	none: 'Nothing sent yet',
	sent: 'Delivered',
	waiting: 'Waiting to be sent',
	retrying: 'Not delivered; will be sent again',
	failed: 'Not delivered',
	lost: 'Notices that never arrived',
	test: 'Send a test',
	testQueued: 'The test is waiting to be sent; its result shows here.',
	testWaiting: 'A test is still on its way.',
	off: 'Switch off',
	offSure: 'Send nothing more to this address and erase its secret?',
	offYes: 'Yes, switch off',
	cancel: 'Cancel',
	offDone: 'Switched off. To turn it on again, add the address anew.'
};

export const NOTICE_ERRORS = {
	'mcp.notice_url': 'The address must start with https:// and hold no user name.',
	'mcp.notice_events': 'Choose at least one.',
	'mcp.too_many_notices': 'You have the most addresses allowed. Switch one off first.',
	length: 'The address is too short or too long.'
};
