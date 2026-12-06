const fmt = new Intl.DateTimeFormat('fa-IR-u-ca-persian', { dateStyle: 'medium', timeStyle: 'short' });

/** Jalali date-time for an ISO timestamp; empty when absent or unparseable. */
export function jalali(iso?: string): string {
	if (!iso) return '';
	const d = new Date(iso);
	return Number.isNaN(d.getTime()) ? '' : fmt.format(d);
}
