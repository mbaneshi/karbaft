/** A table of leases pasted from a spreadsheet, one lease per line. */
import { latinDigits } from '$lib/components/digits';
import { fromJalali } from '$lib/jalali';
import { jalaliMonthLength, rials } from './logic';

export interface Row {
	unit: string;
	name: string;
	phone: string;
	rent_rial: number;
	from: string;
	until: string;
}
export interface Parsed {
	/** 1-based line of the pasted text. */
	line: number;
	row: Row;
	/** A code of `CHARGES.errors`, when the line cannot be sent. */
	problem: string | null;
}

/** `1405/07/01` (or with dashes, in any digits) as `YYYY-MM-DD`; '' when empty, null when no date. */
export function isoOf(text: string): string | null {
	const t = latinDigits(text.trim());
	if (t === '') return '';
	const m = /^(\d{4})[/-](\d{1,2})[/-](\d{1,2})$/.exec(t);
	if (!m) return null;
	const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
	if (y < 1300 || y > 1600 || mo < 1 || mo > 12 || d < 1 || d > jalaliMonthLength(y, mo)) return null;
	return fromJalali(y, mo, d)
		.map((n) => String(n).padStart(2, '0'))
		.join('-');
}

/** Tabs when the text came from a spreadsheet, else commas (Latin or Persian). */
const cells = (line: string) => (line.includes('\t') ? line.split('\t') : line.split(/[,،;]/)).map((c) => c.trim());

/** A heading line holds no digit at all. */
const isHeading = (line: string) => !/\d/.test(latinDigits(line));

/** The first line, when it is read as a heading and so left out; else null. */
export function headingOf(text: string): string | null {
	const first = text.split('\n').find((l) => l.trim() !== '');
	return first !== undefined && isHeading(first) ? first.trim() : null;
}

export function parseTable(text: string): Parsed[] {
	const out: Parsed[] = [];
	text.split('\n').forEach((raw, i) => {
		if (raw.trim() === '') return;
		if (out.length === 0 && headingOf(text) === raw.trim()) return;
		// `latinDigits` drops thousands marks and Latin commas, so cells are cut first.
		const [unit = '', name = '', phone = '', rent = '', from = '', until = ''] = cells(raw);
		const amount = rials(rent);
		const start = isoOf(from);
		const stop = isoOf(until);
		const problem =
			unit === '' || rent === '' || from === ''
				? 'columns'
				: name === ''
					? 'name'
					: amount === null
						? 'amount'
						: !start || stop === null
							? 'date'
							: stop !== '' && stop < start
								? 'before_from'
								: null;
		out.push({
			line: i + 1,
			row: { unit: latinDigits(unit), name, phone: latinDigits(phone), rent_rial: amount ?? 0, from: start ?? '', until: stop ?? '' },
			problem
		});
	});
	return out;
}
