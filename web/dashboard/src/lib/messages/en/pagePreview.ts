export const PAGE_PREVIEW = {
	title: 'Page preview',
	width: 'Preview width',
	phone: 'Phone',
	desktop: 'Computer',
	loading: 'Loading the page…',
	failed: 'The preview is not available; your edit is still up.',
	incomplete: 'One part is not complete yet; the preview updates once it is.',
	badField: (n: string, block: string, field: string) => `In section ${n}, "${block}", the field "${field}" is not right.`,
	more: (n: string) => `And ${n} more.`,
	stale: 'The picture below is from before this change.',
	open: 'Preview'
};

export const movedTo = (name: string, n: string) => `"${name}" moved to position ${n}.`;
