import type { Errors } from './types';

/** The error codes under `prefix`, re-keyed relative to it: `/doc/a` under `/doc` becomes `/a`. */
export function under(codes: Errors, prefix: string): Errors {
	const out: Errors = {};
	for (const [k, v] of Object.entries(codes)) {
		if (k === prefix) out[''] = v;
		else if (k.startsWith(`${prefix}/`)) out[k.slice(prefix.length)] = v;
	}
	return out;
}
