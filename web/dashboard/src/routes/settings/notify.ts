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

/**
 * The one channel the morning brief uses, from the `notify` settings value: a
 * linked Bale chat first, the SMS mobile only without one (the server's rule,
 * `brief.send`).
 */
export function briefChannel(notify: Record<string, unknown>): 'bale' | 'sms' | 'none' {
	const set = (v: unknown) => typeof v === 'string' && v.trim() !== '';
	if (set(notify.bale_chat_id)) return 'bale';
	return set(notify.sms_phone) ? 'sms' : 'none';
}
