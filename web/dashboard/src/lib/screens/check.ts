import { TEXT } from '.';

/**
 * What is wrong with a worded document of `shape` 1, one sentence each. An
 * unknown key is refused, not skipped. A route draws from the document only
 * when this is empty, so a wrong value leaves today's page, never a blank one.
 */
export function frameErrors(doc: object): string[] {
	const out: string[] = [];
	const object = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
	const keys = (at: string, v: unknown, known: string[]): Record<string, unknown> => {
		if (!object(v)) {
			out.push(`${at} must be an object.`);
			return {};
		}
		for (const k of Object.keys(v)) if (!known.includes(k)) out.push(`${k} is not a key of ${at}.`);
		return v;
	};
	const words = (at: string, v: unknown, known: string[]) => {
		for (const [k, x] of Object.entries(keys(at, v, known))) {
			if (!known.includes(k)) continue;
			if (typeof x !== 'string' || !x) out.push(`${at}.${k} must be a text key.`);
			// a record's value needs the screen's declared main read, and no document has one yet
			else if (x.includes('{{')) out.push(`${at}.${k} must be words: the document declares no main read.`);
		}
	};
	const d = keys('the document', doc, ['shape', 'screen', 'arguments', 'header', 'states', 'root']);
	if (d.shape !== 1) out.push('shape must be 1.');
	if (d.header !== undefined) {
		words('header', d.header, ['title', 'description']);
		if (object(d.header) && !('title' in d.header)) out.push('header.title is missing.');
	}
	if (d.states !== undefined) {
		const answers = ['nothingYet', 'nothingHere'];
		for (const [k, v] of Object.entries(keys('states', d.states, answers))) if (answers.includes(k)) words(`states.${k}`, v, ['emptyTitle', 'emptyText']);
	}
	const missing = (v: unknown): void => {
		if (typeof v === 'string' && v.startsWith(TEXT)) out.push(`there are no words for ${v}.`);
		else if (typeof v === 'object' && v !== null) Object.values(v).forEach(missing);
	};
	missing(doc);
	return out;
}
