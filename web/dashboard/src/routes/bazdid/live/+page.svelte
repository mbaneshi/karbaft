<script lang="ts" module>
	import { faDigits } from '$lib/components/digits';
	import { BAZDID } from '$lib/messages/bazdid';

	/** Polls `live` every 15 s while the tab is visible; stops while it is hidden, refreshes on return. */
	export const POLL_MS = 15_000;

	/** «۱۲ دقیقه پیش» from two ISO times; empty when either is missing. */
	export function ago(then: string | null | undefined, now: string): string {
		if (!then) return '';
		const ms = Date.parse(now) - Date.parse(then);
		if (Number.isNaN(ms)) return '';
		const min = Math.floor(Math.max(0, ms) / 60_000);
		if (min < 1) return BAZDID.ago.now;
		if (min < 60) return BAZDID.ago.minutes(faDigits(min));
		const h = Math.floor(min / 60);
		if (h < 24) return BAZDID.ago.hours(faDigits(h));
		return BAZDID.ago.days(faDigits(Math.floor(h / 24)));
	}
</script>

<script lang="ts">
	import { live, type Live } from '$lib/api/bazdid';
	import { jalali } from '$lib/jalali';
	import { draws, fill, SCREENS } from '$lib/screens';
	import ScreenFrame from '$lib/view/ScreenFrame.svelte';
	import { READ } from '$lib/view/reads';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import { pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';

	const r = new Loaded<Live>();
	let hidden = $state(typeof document !== 'undefined' && document.visibilityState === 'hidden');

	$effect(() => {
		const onVisibility = () => (hidden = document.visibilityState === 'hidden');
		document.addEventListener('visibilitychange', onVisibility);
		return () => document.removeEventListener('visibilitychange', onVisibility);
	});

	$effect(() => {
		if (hidden) return;
		void r.run(live, true);
		const t = setInterval(() => void r.run(live, true), POLL_MS);
		return () => clearInterval(t);
	});

	/** The answer as the parts the screen document names. */
	function parts(d: Live | null) {
		const last = d ? ago(d.last_seen, d.at) : '';
		const lastText = last ? BAZDID.lastVisit(last) : BAZDID.noVisitYet;
		return {
			visitors: d?.visitors,
			last_seen: d?.last_seen,
			at: d?.at,
			updated: d ? BAZDID.liveAt(jalali(d.at)) : undefined,
			last_text: d ? lastText : undefined,
			empty_text: d ? `${lastText} ${BAZDID.liveWhy}` : BAZDID.liveWhy,
			pages: d && {
				shape: 'ranking',
				chart: 'none',
				keyLabel: BAZDID.page,
				measures: [{ key: 'visitors', label: BAZDID.visitors }],
				rows: d.pages.map((p) => ({ key: p.path, label: pathLabel(p.path), values: { visitors: p.visitors } }))
			}
		};
	}

	const item = $derived({ ...parts(r.data), [READ]: { status: r.status, error: r.error, retry: r.retry } });
	const doc = $derived(fill(SCREENS['bazdid-live'], { following: !hidden, updated: item.updated, last: item.last_text, emptyText: item.empty_text }));
</script>

<ScreenRefused screen="bazdid-live" ok={draws(SCREENS['bazdid-live'])}>
	<ScreenFrame root={doc} status={r.status} {item} error={r.error} onretry={r.retry} />
</ScreenRefused>
