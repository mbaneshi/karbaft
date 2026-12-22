/** English twin of routes/inbox/messages.ts (same shape). */
export const INBOX = {
	title: 'Approvals',
	intro: 'Everything waiting for your decision, oldest first. Nothing happens until you approve it.',
	sources: {
		proposal: 'Assistant proposal',
		changeset: 'Page change',
		crm_outreach_draft: 'Message ready to send'
	} as Record<string, string>,
	approve: 'Approve',
	reject: 'Reject',
	review: 'Open and review',
	filed: 'Filed',
	expires: 'Expires',
	untrusted: 'From outside content',
	stale: 'The page changed after this proposal',
	empty: 'Nothing is waiting for your decision.',
	emptyText: 'When something needs your approval, it shows up here.',
	refreshFailed: 'The list did not refresh; open the page again.',
	partial: 'Part of the list is not available.',
	notDoneHere: 'This could not be done from here; open its own screen.',
	command: 'Command',
	input: 'Input',
	pages: 'Pages',
	channel: 'Channel',
	channels: { bale: 'Bale', sms: 'SMS', manual: 'Manual' } as Record<string, string>,
	reason: 'Reason',
	listSep: ', ',
	actionLabel: (action: string, source: string) => `${action}: ${source}`
};
