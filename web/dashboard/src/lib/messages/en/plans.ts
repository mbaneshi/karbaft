import type { PurchaseStatus } from '$lib/api/plans';


export const PLANS = {
	nav: 'Plans and sales',
	title: 'Plans and sales',
	intro: 'The plans that site users buy, and their purchases. Payment goes through the Zibal gateway.',
	tabs: { plans: 'Plans', purchases: 'Purchases' },
	add: 'New plan',
	edit: 'Edit',
	empty: 'You have not made a plan yet.',
	emptyText: 'Make a plan so users can buy it from the site\'s "Plans" page.',
	active: 'On sale',
	archived: 'Archived',
	perDays: { one: 'for {n} days', other: 'for {n} days' },
	publicLink: 'Plans page on the site',
	form: {
		newTitle: 'New plan',
		editTitle: 'Edit plan',
		description: 'Price and quotas change only for later purchases.',
		name: 'Plan name',
		slug: 'Address (English)',
		slugHint: 'Lowercase English letters, digits and hyphens; for example pro',
		text: 'Short description',
		price: 'Price (toman)',
		duration: 'Duration (days)',
		storage: 'Storage (GB)',
		maxFile: 'Largest file (MB)',
		shareLinks: 'Simultaneous share links',
		quotaHint: 'Leave empty if this plan has no such quota.',
		position: 'Display order',
		active: 'On sale',
		save: 'Save',
		cancel: 'Cancel',
		saved: 'The plan was saved.'
	},
	quota: {
		storage_bytes: 'Storage: {value}',
		max_file_bytes: 'Largest file: {value}',
		share_links: 'Simultaneous share links: {value}'
	} as Record<string, string>,
	purchases: {
		paidOnly: 'Paid only',
		empty: 'No purchase has been recorded yet.',
		receipt: 'Receipt',
		subject: 'User',
		at: 'Date',
		paidAt: 'Paid',
		expires: 'Valid until',
		refNumber: 'Reference number',
		refunded: 'Refund',
		more: 'Older purchases',
		refund: 'Refund',
		refundTitle: 'Record a manual refund',
		refundText:
			'Return the money outside the system (the gateway panel or a card transfer) and record it here. Recording it cancels the user\'s plan immediately. This cannot be undone.',
		refundAmount: 'Amount returned (toman)',
		refundNote: 'Note (for example the refund reference number)',
		refundSave: 'Record refund',
		refundDone: 'The refund was recorded and the plan was cancelled.'
	},
	status: {
		pending: 'Waiting for payment',
		paid: 'Paid',
		failed: 'Failed',
		expired: 'Expired',
		refunded: 'Refunded'
	} as Record<PurchaseStatus, string>
};

export const PLAN_FIELD_ERRORS = {
	taken: 'Another plan has the same address.',
	multipleOf: 'The price must be a whole number of toman.',
	minimum: 'Below the allowed minimum.',
	maximum: 'Above the allowed maximum.',
	pattern: 'The format is not right.',
	maxLength: 'Longer than allowed.',
	refunded: 'This purchase was already refunded.',
	not_paid: 'Only a paid purchase can be refunded.'
};
