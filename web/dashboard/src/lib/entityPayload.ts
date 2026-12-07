import type { FieldSchema, ObjectSchema } from './types';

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
		out[k] = schema.properties?.[k]?.['x-widget'] === 'blocks' ? pruneEmpty(v) : v;
	}
	return out;
}

/** A value of the right type for a widget-bound field that has none yet. */
export function emptyFor(f: FieldSchema): unknown {
	if (f['x-widget'] === 'blocks') return { sections: [] };
	if (f['x-widget'] === 'bale_link') return null;
	if (f.type === 'array') return [];
	return f.type === 'boolean' ? false : f.type === 'number' || f.type === 'integer' ? 0 : '';
}

/** Fill every schema property `data` lacks with its empty value (widgets bind every field). */
export function fillDefaults(schema: ObjectSchema, data: Record<string, unknown>) {
	for (const [name, f] of Object.entries(schema.properties ?? {})) {
		if (data[name] === undefined) data[name] = emptyFor(f);
	}
}

/**
 * Remove empty strings (recursively) from a block document, so optional props the
 * editor injected as '' are absent, not invalid. Text is otherwise left untouched.
 */
export function pruneEmpty(v: unknown): unknown {
	if (Array.isArray(v)) return v.map(pruneEmpty);
	if (v !== null && typeof v === 'object') {
		return Object.fromEntries(
			Object.entries(v)
				.filter(([, x]) => x !== '' && x !== undefined)
				.map(([k, x]) => [k, pruneEmpty(x)])
		);
	}
	return v;
}
