/**
 * What the operator home's blocks draw (#804, step 1). The dashboard makes
 * every row from a route's answer, with the words of the message files; a
 * component only draws it, as text.
 */

export type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

/** One row of a status list: made by the dashboard, drawn as text. */
export interface StatusRow {
	/** Unique in its list; names the record behind the row. */
	key: string;
	title: string;
	/** The title is a host name, a domain or a site name: drawn left to right. */
	ltr?: boolean;
	/** The second line. */
	sub?: string;
	/** The second line is a host name or a domain: drawn left to right. */
	subLtr?: boolean;
	/** The state in words; its tone is never the only sign. */
	state?: string;
	tone?: Tone;
	/** A date or an age, already in words. */
	when?: string;
}

/** One headline figure of the money block; a balance has no previous period. */
export interface Figure {
	key: string;
	label: string;
	value: number;
	format?: 'number' | 'rial' | 'compact';
	hint?: string;
}
