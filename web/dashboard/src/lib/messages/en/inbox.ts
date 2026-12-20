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
	open: 'Open',
	filed: 'Filed',
	expires: 'Expires',
	untrusted: 'From outside content',
	stale: 'The page changed after this proposal',
	empty: 'Nothing is waiting for your decision.',
	emptyText: 'When something needs your approval, it shows up here.',
	refreshFailed: 'The list did not refresh; open the page again.',
	partial: 'Part of the list is not available.',
	actionLabel: (action: string, summary: string) => `${action}: ${summary}`
};
