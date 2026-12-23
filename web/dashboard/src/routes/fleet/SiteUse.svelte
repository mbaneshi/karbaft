<script lang="ts">
	import { siteUsageDays, type SiteDay, type SiteStatus } from '$lib/api/fleet';
	import { Badge, Button } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { FLEET, cpuText, diskText } from '$lib/messages/fleet';

	let { host, site, today }: { host: string; site: SiteStatus; today: SiteDay | undefined } = $props();

	const T = FLEET.use;
	let u = $derived(site.usage);
	let days = $state<SiteDay[] | null>(null);
	let failed = $state(false);

	const size = (n: number | null | undefined) => (n == null ? FLEET.none : diskText(n));

	async function look() {
		failed = false;
		try {
			days = (await siteUsageDays(host, site.site)).days;
		} catch {
			failed = true;
		}
	}
</script>

{#if !u}
	<span class="muted" data-testid="no-usage">{T.none}</span>
{:else}
	<div class="use" data-testid="usage">
		<span>{T.memory}: {size(u.memory_bytes)} {T.of} {size(u.memory_high_bytes)}</span>
		<span class="muted">{T.peak}: {size(u.memory_peak_bytes)}</span>
		{#if today}
			<span>{T.cpu}: {cpuText(today.cpu_used_nsec)}</span>
			<span>{T.restarts}: {faDigits(today.restarts)}</span>
		{/if}
		<span>{T.disk}: {size(u.data_bytes)}</span>
		<span class="muted">{T.files}: {size(u.files_bytes)} · {T.database}: {size(u.database_bytes)}</span>
		{#each today?.warnings ?? [] as w (w)}<Badge tone="warning">{T.warnings[w]}</Badge>{/each}
		<Button variant="secondary" onclick={look}>{T.month}</Button>
		{#if failed}<span role="alert">{T.failed}</span>{/if}
		{#if days}
			<table data-testid="days">
				<thead><tr><th>{T.day}</th><th>{T.most}</th><th>{T.cpu}</th><th>{T.disk}</th></tr></thead>
				<tbody>
					{#each days as d (d.day)}
						<tr>
							<td>{jalali(`${d.day}T12:00:00+03:30`)}</td>
							<td>{size(d.memory_most_bytes)}</td>
							<td>{cpuText(d.cpu_used_nsec)}</td>
							<td>{size(d.data_bytes)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>
{/if}

<style>
	.use {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.25rem;
	}
	.muted {
		color: var(--color-text-muted);
	}
	th,
	td {
		text-align: start;
		padding: 0.125rem var(--space-gap-inline);
	}
</style>
