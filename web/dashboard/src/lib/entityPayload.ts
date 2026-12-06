import type { ObjectSchema } from './types';

/**
 * Widgets bind every field, so the form value carries injected defaults
 * ('' / 0 / false). Drop the ones the user never really supplied so the
 * server sees an absent field rather than a bogus value.
 * `original` is the loaded entity data: keys present there are real values.
 */
export function entityPayload(
	schema: ObjectSchema,
	value: Record<string, unknown>,
	original: Record<string, unknown> = {}
): Record<string, unknown> {
	const required = new Set(schema.required ?? []);
	const out: Record<string, unknown> = {};
	for (const [k, v] of Object.entries(value)) {
		const known = schema.properties?.[k] !== undefined;
		if (known) {
			if (v === '' || v === undefined) continue;
			if (!required.has(k) && v === 0 && !(k in original)) continue;
		}
		out[k] = v;
	}
	return out;
}
