import { once } from '$lib/once';
import { latinDigits } from '$lib/components/digits';
/** The appointment screens' I/O: commands for the day, the generic entity API for the switches row. */
import { DATE_TAG, LATIN } from '$lib/i18n';
import { runCommand } from '$lib/api/commands';
import { createEntity, listEntities, updateEntity } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import { usable } from '$lib/moduleState';
import type { EntityInfo, EntityRow } from '$lib/types';

export interface DayBooking {
	id: string;
	start_label: string;
	end_label: string;
	service: string;
	service_id: string;
	status: string;
	name: string;
	mobile: string;
	tracking_code: string;
	allowed: string[];
	/** `appointment.reschedule` can move it (booked, confirmed, pending approval). */
	movable: boolean;
	/** What became of its reminder; none before it is due. */
	reminder?: ReminderLine | null;
}
export interface ReminderLine {
	/** Where the text stands (`outbox::Stage`), and why it did not arrive (`provider:code`). */
	message: { stage: string; why: string | null } | null;
	/** `approval` or `no_texts`. */
	reason: string | null;
}
export interface DayProvider {
	id: string;
	name: string;
	bookings: DayBooking[];
}
export interface DayOut {
	date_label: string;
	providers: DayProvider[];
	/** The site's word for whom a booking is with (booking settings); older servers omit it. */
	provider_label?: string;
}
export interface SlotsOut {
	services: { id: string; name: string; duration_min: number }[];
	providers: { id: string; name: string; title: string }[];
	any_provider: boolean;
	/** As `DayOut.provider_label`. */
	provider_label?: string;
	slots: { start: string; label: string; token: string }[];
	empty_note: boolean;
}

export interface UpcomingBooking {
	id: string;
	date: string;
	day_label: string;
	start_label: string;
	service: string;
	provider: string;
	name: string;
	mobile: string;
	status: string;
	tracking_code: string;
	updated_at: string;
}
/** The program writes its day labels in Jalali Persian; English writes them from the ISO day. */
const englishDay = (date: string, weekday?: 'long') =>
	new Intl.DateTimeFormat(DATE_TAG, { weekday, day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${date}T12:00:00Z`));

const times = <T extends { start_label: string; end_label?: string }>(b: T): T => ({
	...b,
	start_label: latinDigits(b.start_label),
	...(b.end_label === undefined ? {} : { end_label: latinDigits(b.end_label) })
});

/** Bookings ahead (soonest first) or past (newest first); `live` leaves out cancelled, attended and missed. */
export const loadUpcoming = (input: { past?: boolean; live?: boolean; limit?: number }) =>
	runCommand<{ bookings: UpcomingBooking[]; waiting: number }>('appointment.upcoming', input).then((r) =>
		LATIN ? { ...r, bookings: r.bookings.map((b) => ({ ...times(b), day_label: englishDay(b.date) })) } : r
	);

/** The word for a booking status, from the entity's own labels. */
export function statusLabel(info: Record<string, EntityInfo> | null, status: string): string {
	const f = info?.booking?.schema.properties?.status as { enum?: string[]; 'x-labels'?: string[] } | undefined;
	return f?.['x-labels']?.[f.enum?.indexOf(status) ?? -1] ?? status;
}

/** The module's entity types when it is enabled; null when it is off or absent. */
export async function apptInfo(): Promise<Record<string, EntityInfo> | null> {
	const m = (await modules()).find((x) => x.id === 'appointments' && usable(x));
	return m ? Object.fromEntries(m.entities.map((e) => [e.type, e])) : null;
}

export const loadDay = (date: string) =>
	runCommand<DayOut>('appointment.day', { date }).then((d) => (LATIN ? { ...d, date_label: englishDay(date, 'long'), providers: d.providers.map((p) => ({ ...p, bookings: p.bookings.map(times) })) } : d));
export const setStatus = (booking: string, status: string) => runCommand('appointment.set_status', { booking, status });
/** The staff view of free times: the online switches, notice and horizon do not apply. */
export const findSlots = (input: { service?: string; provider?: string; day?: string }) =>
	runCommand<SlotsOut>('appointment.find_slots', { ...input, staff: true }).then((r) =>
		LATIN ? { ...r, slots: r.slots.map((s) => ({ ...s, label: latinDigits(s.label) })) } : r
	);
/** What a booking was asked to be, as the day's list shows it. */
interface Asked {
	day: string;
	/** The start as the picker and the list both write it. */
	label: string;
	service: string;
	provider?: string;
	name?: string;
}
type Answer = { booking: string; tracking_code?: string };

/**
 * A booking is made once (`$lib/once`). The server answers a key it has seen with
 * the booking of the first try, looking only at the mobile (or at the booking
 * moved), and does not say that it is the old one. So after a try whose answer
 * never came, the list of the day says whether what stands is what was asked now:
 * nobody is told a time that is not theirs.
 */
const bookOnce = (name: string, about: string, input: Record<string, unknown>, asked: Asked) =>
	once<Answer>(name, about, (idempotency_key) => runCommand<Answer>(name, { ...input, idempotency_key }), {
		conflict: 'idempotency.conflict',
		mine: async (got, retried) => {
			if (!retried) return true;
			for (const p of (await loadDay(asked.day)).providers) {
				const b = p.bookings.find((x) => x.id === got.booking);
				if (b) return b.start_label === asked.label && b.service_id === asked.service && (!asked.provider || p.id === asked.provider) && (asked.name === undefined || b.name === asked.name);
			}
			return false;
		}
	});

/** Moves a booking to `start` (with `provider`, or the same one). */
export const reschedule = (m: { booking: string; start: string; provider?: string }, asked: Asked) => bookOnce('appointment.reschedule', m.booking, m, asked);
export const book = (b: { service: string; provider?: string; start: string; name: string; mobile: string; notify: boolean }, asked: Asked) =>
	bookOnce('appointment.book', 'new', { ...b, answers: {} }, { ...asked, name: b.name });

/** The one `booking_settings` row, or null before the first save. */
export async function loadSettings(): Promise<EntityRow | null> {
	return (await listEntities('booking_settings', { limit: 1 })).items[0] ?? null;
}

/** Creates the row on first save, updates it after; returns what to hold for the next save. */
export async function saveSettings(
	row: { id: string; version: number } | null,
	data: Record<string, unknown>
): Promise<{ id: string; version: number }> {
	if (!row) return createEntity('booking_settings', data);
	const r = await updateEntity('booking_settings', row.id, data, row.version);
	return { id: row.id, version: r.version };
}
