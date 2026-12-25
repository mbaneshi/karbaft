<script lang="ts">
	/**
	 * How much work each site took, from the rows people write down
	 * (`fleet_site_work`): the making up to the day it went live, and the care
	 * after it. The middle stands on live sites only; with none there is no number.
	 */
	import { base } from '$app/paths';
	import { workSummary, type WorkSummary } from '$lib/api/fleet';
	import { Button, Ltr } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { FLEET, minutesText } from '$lib/messages/fleet';

	const T = FLEET.work;
	let sum = $state<WorkSummary | null>(null);
	let failed = $state(false);

	async function load() {
		failed = false;
		try {
			sum = await workSummary();
		} catch {
			failed = true;
		}
	}
	$effect(() => {
		void load();
	});
</script>

<section aria-labelledby="site-work" data-testid="site-work">
	<h2 id="site-work">{T.title}</h2>
	<p class="muted">{T.intro}</p>
	{#if failed}
		<p role="alert">{FLEET.use.failed} <Button variant="secondary" onclick={load}>{T.again}</Button></p>
	{:else if sum}
		{#if sum.sites.length === 0}
			<p>{T.none}</p>
		{:else}
			<p data-testid="middle">
				{#if sum.middle_person_minutes === null || sum.middle_days === null}
					{T.noLive}
				{:else}
					{T.middle(sum.live, minutesText(sum.middle_person_minutes), sum.middle_days)}
				{/if}
			</p>
			<div class="scroll">
				<table>
					<thead>
						<tr><th>{FLEET.cols.site}</th><th>{T.first}</th><th>{T.live}</th><th>{T.days}</th><th>{T.person}</th><th>{T.assistant}</th><th>{T.care}</th></tr>
					</thead>
					<tbody>
						{#each sum.sites as s (s.site)}
							<tr>
								<td><Ltr text={s.site} /></td>
								<td>{jalali(`${s.first_day}T12:00:00Z`)}</td>
								<td>{s.live_on ? jalali(`${s.live_on}T12:00:00Z`) : T.notYet}</td>
								<td>{s.days === null ? FLEET.none : faDigits(s.days)}</td>
								<td>{minutesText(s.making_person)}</td>
								<td>{minutesText(s.making_assistant)}</td>
								<td>{minutesText(s.care_person + s.care_assistant)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
		<p><a href="{base}/e/fleet_site_work">{T.write}</a></p>
	{/if}
</section>

<style>
	section {
		display: grid;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-stack);
	}
	h2,
	p {
		margin: 0;
	}
	.muted {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.scroll {
		overflow-x: auto;
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
	}
	th,
	td {
		text-align: start;
		padding: 0.375rem var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	th {
		color: var(--color-text-muted);
		font-weight: 600;
	}
</style>
