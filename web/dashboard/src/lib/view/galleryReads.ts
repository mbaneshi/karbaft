/**
 * The gallery's read provider (UI primitives stage 6b-1): the reads the
 * view Definitions' fixtures name, answered at once from the same in-memory
 * fixtures the catalog entries use, so a fixture drawn through `ViewTree`
 * is the gallery's drawing.
 */
import type { Overview } from '$lib/api/bazdid';
import type { ViewBind } from '$lib/api/views';
import { DAYS, emptyLoader, failing, LEAD_COLUMNS, loading, memoryLoader, revealSlot, VISITS } from '$lib/components/data/fixtures';
import { CASES, FORM_CASE_EDIT, FORM_SALES_NEW, SALES } from '$lib/components/patterns/fixtures';
import type { EntityDescription } from '$lib/components/patterns';
import { bazdidItem, type Item, type ReadProvider, type RecordsSource } from './reads';

const VISITORS = VISITS[0].points.map((p) => p.y);
const VIEWS = VISITS[1].points.map((p) => p.y);

/** Fourteen days of the gallery's visits, as `GET /v1/bazdid/overview` answers. */
export const OVERVIEW: Overview = {
	range: { from: DAYS[0], to: DAYS[DAYS.length - 1] },
	totals: { visitors: 2086, views: 4946, avg_seconds: 125, bounce_rate: 0.38 },
	trend: DAYS.map((day, i) => ({ day, visitors: VISITORS[i], views: VIEWS[i] })),
	previous: { visitors: 1740, views: 4210, avg_seconds: 140, bounce_rate: 0.45 }
};

const LEADS: EntityDescription = { label: 'سرنخ', labelPlural: 'سرنخ‌ها', columns: LEAD_COLUMNS, schema: { type: 'object', properties: {} }, commands: {} };

const lead = (load: RecordsSource['load'], slot = false): RecordsSource => ({ entity: LEADS, load, ...(slot ? { revealSlot } : {}) });

/** Made once, so a redraw gets the same loaders. */
const RECORDS: Record<string, RecordsSource> = {
	'daftar.browse:sales': SALES,
	'daftar.browse:case': CASES,
	'daftar.browse:leads': lead(memoryLoader(), true),
	'daftar.browse:leads-loading': lead(loading),
	'daftar.browse:leads-empty': lead(emptyLoader),
	'daftar.browse:leads-error': lead(failing),
	'daftar.row:sales-form': { entity: FORM_SALES_NEW.entity, load: SALES.load, run: FORM_SALES_NEW.run },
	// `record-view`'s fixture: a new purchase request, so nothing is asked for.
	'entities.row': {
		entity: {
			label: 'درخواست خرید',
			labelPlural: 'درخواست‌های خرید',
			columns: [],
			titleColumn: 'name',
			commands: {},
			schema: { type: 'object', required: ['name'], properties: { name: { type: 'string', 'x-label': 'نام', 'x-widget': 'text' }, message: { type: 'string', 'x-label': 'پیام', 'x-widget': 'textarea' } } }
		},
		load: emptyLoader
	},
	'daftar.row:case-form:1': {
		entity: FORM_CASE_EDIT.entity,
		load: CASES.load,
		run: FORM_CASE_EDIT.run,
		row: { id: FORM_CASE_EDIT.id, version: FORM_CASE_EDIT.version, value: FORM_CASE_EDIT.value, title: FORM_CASE_EDIT.title }
	}
};

const ITEM = bazdidItem(OVERVIEW);

export const galleryReads: ReadProvider = {
	item(bind: ViewBind): Item | undefined {
		return bind.from === 'bazdid.overview' ? ITEM : undefined;
	},
	records(bind: ViewBind): RecordsSource {
		const w = bind.where ?? {};
		const key = [bind.from, w.table, w.key].filter((x) => x !== undefined).join(':');
		const s = RECORDS[key];
		if (!s) throw new Error(`gallery: no records for ${key}`);
		return { ...s, sample: true };
	},
	items(): Item[] {
		return [];
	}
};
