import type { ObjectSchema } from '$lib/types';

/**
 * The notify schema for a site without its own Bale bot: the Bale chat field
 * is marked `x-hidden` (a link code would go nowhere), the rest (the SMS
 * mobile) stays. A copy; the server schema is left as it was. The form still
 * submits the whole value, so a stored `bale_chat_id` is saved unchanged.
 */
export function withoutBaleChat(schema: ObjectSchema): ObjectSchema {
	const props = schema.properties ?? {};
	if (!props.bale_chat_id) return schema;
	return { ...schema, properties: { ...props, bale_chat_id: { ...props.bale_chat_id, 'x-hidden': true } } };
}
