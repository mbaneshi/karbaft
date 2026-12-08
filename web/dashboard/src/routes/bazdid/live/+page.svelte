<script lang="ts" module>
	/** Polls `live` every 15 s while the tab is visible; stops while it is hidden, refreshes on return. */
	export const POLL_MS = 15_000;
</script>

<script lang="ts">
	import { live, type Live } from '$lib/api/bazdid';
	import { StatCard } from '$lib/components/data';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { jalali } from '$lib/jalali';
	import { BAZDID } from '$lib/messages/bazdid';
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
</script>

<section aria-labelledby="bz-live" class="live">
	<h2 id="bz-live" class="kit-visually-hidden">{BAZDID.liveTitle}</h2>
	<p class="desc">{BAZDID.liveDesc}</p>
	{#if r.data}
		<div class="now">
			<StatCard label={BAZDID.liveTitle} value={r.data.visitors} hint={BAZDID.liveAt(jalali(r.data.at))} />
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
	emptyText={BAZDID.liveWhy}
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
	.now {
		max-inline-size: 22rem;
	}
	.desc {
		margin: 0;
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
	}
</style>
