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
			// An amount starts empty, never at 0: left empty it is absent, and a 0 was typed.
			if (schema.properties![k]['x-money'] === true) {
				if (v !== null) out[k] = v;
				continue;
			}
			// A nullable field left empty (or cleared) is absent: the server reads it as «inherit».
			if (v === null && isNullable(schema.properties![k]) && !required.has(k)) continue;
			if (!required.has(k) && v === 0 && !(k in original)) continue;
		}
		out[k] = schema.properties?.[k]?.['x-widget'] === 'blocks' ? pruneEmpty(v) : v;
	}
	return out;
}

export const isNullable = (f: FieldSchema) => Array.isArray(f.type) && f.type.includes('null');

/** A value of the right type for a widget-bound field that has none yet. */
export function emptyFor(f: FieldSchema): unknown {
	if (f['x-widget'] === 'blocks') return { sections: [] };
	// A group of fields (an object with `properties`) starts empty; its fields fill in when it renders.
	if (f.properties && (f.type === 'object' || f.type === undefined)) return {};
	// An optional choice starts as its «none» value.
	if (isNullable(f) && f.enum) return null;
	if (f['x-widget'] === 'bale_link') return null;
	// A colour that may be left out starts left out: an empty string is not a colour.
	if (isNullable(f) && f['x-widget'] === 'color') return null;
	if (isNullable(f) && f['x-widget'] === undefined && !(f.type as string[]).includes('string')) return null;
	// An amount starts empty: a 0 nobody typed could be saved unnoticed.
	if (f['x-money'] === true) return null;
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
 * A stored settings object as the form needs it: every field present.
 * A group stores what was last saved, so a field added since (or one a
 * partial write left out) is absent; the server reads it as the schema's
 * `default`, and so does the form. Without a value, a widget's bound
 * prop is `undefined` and Svelte refuses the binding, which aborts the
 * whole render (the page stays on its loading placeholder).
 */
export function settingsValue(schema: ObjectSchema, stored: Record<string, unknown>): Record<string, unknown> {
	const out = { ...stored };
	for (const [name, f] of Object.entries(schema.properties ?? {})) {
		if (out[name] === undefined) out[name] = f.default !== undefined ? structuredClone(f.default) : emptyFor(f);
	}
	return out;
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
