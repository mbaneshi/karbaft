const fmt = new Intl.DateTimeFormat('fa-IR-u-ca-persian', { dateStyle: 'medium', timeStyle: 'short' });

/** Jalali date-time for an ISO timestamp; empty when absent or unparseable. */
export function jalali(iso?: string): string {
	if (!iso) return '';
	const d = new Date(iso);
	return Number.isNaN(d.getTime()) ? '' : fmt.format(d);
}

const dayFmt = new Intl.DateTimeFormat('fa-IR-u-ca-persian', {
	month: 'short',
	day: 'numeric',
	timeZone: 'UTC'
});

/** Short Jalali label for a `YYYY-MM-DD` calendar day; empty when malformed. */
export function jalaliDay(day: string): string {
	if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) return '';
	const d = new Date(`${day}T12:00:00Z`);
	return Number.isNaN(d.getTime()) ? '' : dayFmt.format(d);
}
