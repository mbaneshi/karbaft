/**
 * What the schema form reads from a JSON schema's dashboard annotations
 * (#107). The server is the one source: `x-order` (on the object) lists the
 * visible fields in order, `x-hidden` keeps an internal field off the form,
 * `x-show-when` shows a field only while other fields hold given values, and
 * `x-labels` names each `enum` value in Persian (same order as `enum`).
 */
import type { FieldSchema, ObjectSchema } from './types';
import type { Option } from './components/types';

/** The fields to show, in order: `x-order` first, then any unlisted field by name; hidden fields left out. */
export function orderedFields(schema: ObjectSchema): [string, FieldSchema][] {
	const props = schema.properties ?? {};
	const order = schema['x-order'] ?? [];
	const rank = (k: string) => {
		const i = order.indexOf(k);
		return i === -1 ? order.length : i;
	};
	return Object.entries(props)
		.filter(([, f]) => f['x-hidden'] !== true)
		.sort(([a], [b]) => rank(a) - rank(b) || a.localeCompare(b));
}

/** True when the field's `x-show-when` conditions hold for `value` (or it has none). */
export function isShown(field: FieldSchema, value: Record<string, unknown>): boolean {
	const when = field['x-show-when'];
	if (!when) return true;
	return Object.entries(when).every(([k, v]) => value[k] === v);
}

/**
 * The select options of an enum field: each value with its Persian label.
 * A value without a label shows a neutral placeholder rather than the raw
 * English value (the Rust tests keep every kernel enum labelled).
 */
export function enumOptions(field: FieldSchema, missing = '—'): Option[] {
	const labels = field['x-labels'] ?? [];
	return (field.enum ?? []).map((v, i) => ({ value: String(v), label: labels[i] || missing }));
}
