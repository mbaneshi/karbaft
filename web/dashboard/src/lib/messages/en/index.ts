export const BASE_PROBLEMS: Record<string, string> = {
	'auth.unauthenticated': 'Please sign in again.',
	'auth.invalid_credentials': 'The username or password is not right.',
	'auth.wrong_password': 'The current password is not right.',
	'auth.too_many_attempts': 'Too many failed attempts; try again in a few minutes.',
	'auth.weak_password': 'The new password must be at least 8 characters and differ from the current one.',
	'auth.forbidden': 'You are not allowed to do this.',
	'command.not_found': 'This command does not exist.',
	'command.needs_approval': 'This action needs approval.',
	'settings.unknown_group': 'Settings group not found.',
	'settings.conflict': 'These settings were changed elsewhere. Refresh the page.',
	'entity.not_found': 'This item was not found.',
	'entity.conflict': 'This item was changed elsewhere. Reload it.',
	'entity.referenced': 'Other items still link to this one; change or delete them first.',
	'changeset.not_found': 'This suggestion was not found.',
	'changeset.decided': 'A decision was already made on this suggestion.',
	'changeset.stale': 'The page changed after this suggestion; ask the assistant again.',
	'agent.unavailable': 'The AI assistant is unavailable right now.',
	'agent.conversation_not_found': 'This conversation was not found.',
	'block.not_found': 'This block was not found.',
	'block.taken': 'This block id is already in use.',
	'block.type': 'This block type is not valid.',
	'module.disabled': 'This section is not enabled.',
	'capability.missing': 'This capability is not set up for this site.',
	'validation.failed': 'A few things need fixing.',
	'request.malformed': 'The request is not valid.',
	rate_limited: 'Too many attempts; try again shortly.',
	internal: 'Server error. Try again.'
};

export const PROBLEM_FALLBACK = 'Something went wrong. Try again.';

export const FIELDS: Record<string, string> = {
	maxLength: 'Longer than allowed.',
	pattern: 'The format is not right.',
	type: 'The type of value is not right.',
	required: 'This field is required.',
	additionalProperties: 'Unknown field.',
	enum: 'Choose one of the options.',
	minimum: 'Smaller than allowed.',
	maximum: 'Larger than allowed.',
	minItems: 'Fewer items than allowed.',
	maxItems: 'More items than allowed.',
	contrast: 'This colour is hard to read on its background; pick another.',
	slug: 'An address may only contain lowercase English letters, digits and hyphens, and must not be a reserved address.',
	'slug.taken': 'This address is already in use.',
	phone: 'The mobile number is not valid.',
	ref: 'The selected item was not found; choose again.',
	'block.id': 'A block id may only contain lowercase English letters, digits and hyphens.',
	'block.unknown': 'This block type is not known.',
	'block.duplicate_id': 'This block id is a duplicate.',
	'block.variant': 'This layout does not exist for this block.',
	'scale.order': 'The steps are out of order: each step must be larger than the one before it.',
	'bind.shape': "This block's data settings are not right.",
	'bind.source': 'This data source does not exist for this block.',
	'bind.where': 'This filter is not right for this data source.',
	'bind.limit': "The number is outside this data source's limit.",
	'bind.count': 'A page may hold at most eight blocks that read data.',
	'node.bind': 'This block reads no data and takes no data settings.'
};

export const FIELD_FALLBACK = 'The value is not right.';
export const MIN_LENGTH_EMPTY = 'This field must not be empty.';
export const MIN_LENGTH_SHORT = 'Shorter than allowed.';
