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
	import { StatCard } from '$lib/components/data';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { jalali } from '$lib/jalali';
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

	const last = $derived(r.data ? ago(r.data.last_seen, r.data.at) : '');
	const lastText = $derived(last ? BAZDID.lastVisit(last) : BAZDID.noVisitYet);
</script>

<section aria-labelledby="bz-live" class="live">
	<h2 id="bz-live" class="kit-visually-hidden">{BAZDID.liveTitle}</h2>
	<div class="bar">
		<p class="desc">{BAZDID.liveDesc}</p>
		<p class="status" data-state={hidden ? 'off' : 'on'} title={hidden ? undefined : BAZDID.liveOnHint}>
			<span class="dot" aria-hidden="true"></span>
			<span class="word">{hidden ? BAZDID.liveOff : BAZDID.liveOn}</span>
			{#if r.data}<span class="at">{BAZDID.liveAt(jalali(r.data.at))}</span>{/if}
		</p>
	</div>
	{#if r.data}
		<div class="now">
			<StatCard label={BAZDID.liveTitle} value={r.data.visitors} compare={false} hint={lastText} />
		</div>
	{/if}
	{#if hidden}<p class="desc" role="status">{BAZDID.livePaused}</p>{/if}
</section>

<ReportPanel
	title={BAZDID.livePages}
	status={r.status}
	error={r.error}
	onretry={r.retry}
	emptyTitle={BAZDID.liveNone}
	emptyText={r.data ? `${lastText} ${BAZDID.liveWhy}` : BAZDID.liveWhy}
	emptyIcon="users"
	data={r.data && {
		shape: 'ranking',
		chart: 'none',
		keyLabel: BAZDID.page,
		measures: [{ key: 'visitors', label: BAZDID.visitors }],
		rows: r.data.pages.map((p) => ({ key: p.path, label: pathLabel(p.path), values: { visitors: p.visitors } }))
	}}
/>

<style>
	.live {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem 1rem;
	}
	.now {
		max-inline-size: 22rem;
	}
	.desc {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.status {
		margin: 0;
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.word {
		font-weight: 700;
		color: var(--color-text-default);
	}
	.dot {
		position: relative;
		inline-size: 0.6rem;
		block-size: 0.6rem;
		border-radius: 50%;
		background: var(--color-state-success);
	}
	[data-state='off'] .dot {
		background: var(--color-text-muted);
	}
	/* a soft ring that breathes while polling; still under reduced motion */
	[data-state='on'] .dot::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background: var(--color-state-success);
		animation: pulse 2s ease-out infinite;
	}
	@keyframes pulse {
		from {
			transform: scale(1);
			opacity: 0.6;
		}
		to {
			transform: scale(2.6);
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		[data-state='on'] .dot::after {
			animation: none;
			opacity: 0;
		}
	}
</style>
