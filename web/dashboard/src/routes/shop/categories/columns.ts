/**
 * The page's document says the head, the table and the two buttons. How the
 * four columns are worded is still code, until a document can name formats.
 */
import type { Row } from '$lib/api/daftar';
import { apiReads } from '$lib/view/apiReads';
import type { ReadProvider, RecordsSource } from '$lib/view/reads';
import type { EntityRow } from '$lib/types';
import { ENTITIES } from '$lib/messages/entities';
import { categoryRow } from '../logic';
import { SHOP } from '../messages';

export const columns = [
	{ key: 'name', label: SHOP.colName, kind: 'text' as const },
	{ key: 'attributes', label: SHOP.colAttributes, kind: 'text' as const },
	{ key: 'status', label: ENTITIES.colStatus, kind: 'text' as const },
	{ key: 'updated_at', label: ENTITIES.colUpdated, kind: 'datetime' as const, sortable: true }
];

const value = (r: Row, key: string) => {
	const c = r.cells[key];
	return c.state === 'value' ? c.value : null;
};

const worded = (r: Row) =>
	categoryRow({
		id: r.key,
		version: r.version,
		updated_at: value(r, 'updated_at'),
		data: { name: value(r, 'name'), attributes: value(r, 'attributes'), published: value(r, 'published') }
	} as EntityRow);

export function categoryReads(reads: ReadProvider = apiReads()): ReadProvider {
	return {
		...reads,
		records: async (bind) => {
			const s: RecordsSource = await Promise.resolve(reads.records(bind)).catch((e: { off?: boolean }) => {
				// The shop's own sentence, as its other pages say it.
				throw e.off ? Object.assign(new Error(SHOP.off), { off: true }) : e;
			});
			return {
				...s,
				entity: { ...s.entity, columns },
				load: (...args: Parameters<RecordsSource['load']>) => s.load(...args).then((p) => ({ ...p, rows: p.rows.map(worded) }))
			};
		}
	};
}
