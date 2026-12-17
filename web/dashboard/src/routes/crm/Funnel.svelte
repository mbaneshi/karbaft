<script lang="ts">
	import { base } from '$app/paths';
	import { Link } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { crmInfo, enumLabels, listAll } from './data';
	import { assetStats, funnel, STAGES, type AssetStat, type Funnel, type Row } from './logic';
	import { CRM } from './messages';

	/**
	 * «قیف فروش» on the dashboard home: how many were found, scored, at each
	 * stage, contacted, replied and won, plus the best growth assets. Hidden
	 * when the CRM is off. A type the person cannot read counts as empty.
	 */
	let f = $state<Funnel | null>(null);
	let assets = $state<AssetStat[]>([]);
	let labels = $state<Record<string, string>>({});

	const rowsOf = async (type: string): Promise<Row[]> => {
		try {
			return (await listAll(type)).items;
		} catch {
			return [];
		}
	};

	$effect(() => {
		(async () => {
			try {
				const info = await crmInfo();
				if (!info) return;
				const [businesses, opps, activities, growth] = await Promise.all([
					rowsOf('crm_business'),
					rowsOf('crm_opportunity'),
					rowsOf('crm_activity'),
					rowsOf('crm_growth_asset')
				]);
				labels = enumLabels(info.crm_opportunity, 'stage');
				assets = assetStats(activities, growth).slice(0, 5);
				f = funnel(businesses, opps, activities);
			} catch {
				f = null;
			}
		})();
	});

	const n = (v: number) => faDigits(v);
	const empty = $derived(
		!!f && f.found + f.scored + f.outreach + f.replies + f.linksOpened + STAGES.reduce((a, s) => a + f!.stages[s], 0) === 0
	);
</script>

{#if f}
	<section aria-labelledby="ov-funnel" class="funnel" data-testid="funnel">
		<h2 id="ov-funnel">{CRM.funnelTitle}</h2>
		<ul class="counts">
			<li data-testid="funnel-found"><span class="num">{n(f.found)}</span><span class="lbl">{CRM.funnelFound}</span></li>
			<li data-testid="funnel-scored"><span class="num">{n(f.scored)}</span><span class="lbl">{CRM.funnelScored}</span></li>
			{#each STAGES.filter((s) => f!.stages[s] > 0) as s (s)}
				<li data-testid="funnel-stage-{s}"><span class="num">{n(f.stages[s])}</span><span class="lbl">{labels[s] ?? s}</span></li>
			{/each}
			<li data-testid="funnel-outreach"><span class="num">{n(f.outreach)}</span><span class="lbl">{CRM.funnelOutreach}</span></li>
			<li data-testid="funnel-replies"><span class="num">{n(f.replies)}</span><span class="lbl">{CRM.funnelReplies}</span></li>
			<li data-testid="funnel-opened"><span class="num">{n(f.linksOpened)}</span><span class="lbl">{CRM.funnelOpened}</span></li>
			<li data-testid="funnel-won"><span class="num">{n(f.won)}</span><span class="lbl">{CRM.funnelWon}</span></li>
		</ul>
		{#if empty}
			<p class="none">{CRM.funnelEmpty}</p>
		{/if}
		{#if assets.length}
			<h3>{CRM.funnelAssets}</h3>
			<ul class="assets">
				{#each assets as a (a.tag)}
					<li data-testid="funnel-asset-{a.tag}">
						<strong>{a.title}</strong>
						<span class="sub">{CRM.funnelSent} {n(a.sent)}</span>
						<span class="sub">{CRM.funnelReply} {n(a.replies)}</span>
						<span class="sub">{CRM.funnelOpen} {n(a.opened)}</span>
					</li>
				{/each}
			</ul>
		{/if}
		<p class="more"><Link href="{base}/crm">{CRM.funnelAll}</Link></p>
	</section>
{/if}

<style>
	.funnel {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	h3 {
		margin: var(--space-gap-stack) 0 0.4rem;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.4rem;
	}
	.counts {
		grid-template-columns: repeat(auto-fill, minmax(7rem, 1fr));
	}
	.counts li {
		display: grid;
		gap: 0.1rem;
		padding: 0.6rem var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.num {
		font-size: var(--font-size-lg);
		font-weight: 700;
	}
	.lbl,
	.sub,
	.none {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.none {
		margin: 0.5rem 0 0;
	}
	.assets li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.6rem;
		padding: 0.6rem var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.more {
		margin: 0.5rem 0 0;
		font-size: var(--font-size-sm);
	}
</style>
