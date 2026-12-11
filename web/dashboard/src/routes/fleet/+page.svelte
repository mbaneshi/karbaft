<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { fleetStatus, type FleetStatus, type HostRow } from '$lib/api/fleet';
	import { Badge, EmptyState, ErrorPanel, Ltr, PageHeader, Skeleton } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { FLEET, ageText, diskText, errorKind } from '$lib/messages/fleet';

	let status = $state<FleetStatus | null>(null);
	let loadError = $state('');
	/** The clock, read once per load so a render is deterministic (tests fake `Date`). */
	let now = $state(Date.now());

	async function load() {
		loadError = '';
		try {
			status = await fleetStatus();
			now = Date.now();
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		load();
	});

	const ageOf = (iso: string) => ageText((now - new Date(iso).getTime()) / 1000);

	/** Last-ok sites are only a memory when the host is failing or silent: dim them, no green or red. */
	const isCurrent = (h: HostRow, stale: boolean) => h.ok && !stale;

	/** Silent: no healthy report within the window (or never one). Distinct from a poll error. */
	function silence(h: HostRow, afterSecs: number): { stale: boolean; age: string } {
		if (!h.last_ok_at) return { stale: true, age: '' };
		const secs = (now - new Date(h.last_ok_at).getTime()) / 1000;
		return { stale: secs > afterSecs, age: ageText(secs) };
	}
</script>

<PageHeader title={FLEET.title} description={FLEET.intro} />

{#if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !status}
	<Skeleton lines={4} />
{:else if status.hosts.length === 0}
	<div data-testid="empty"><EmptyState title={FLEET.empty} text={FLEET.emptyText} icon="map-pin" /></div>
{:else}
	<ul class="hosts">
		{#each status.hosts as h (h.host_id)}
			{@const s = silence(h, status.stale_after_secs)}
			{@const r = h.report}
			<li class="card" aria-labelledby="fh-{h.host_id}">
				<div class="head">
					<strong id="fh-{h.host_id}"><Ltr text={h.host_id} /></strong>
					{#if h.received_at}<span class="muted">{FLEET.lastReport}: {ageOf(h.received_at)}</span>{/if}
					{#if h.error}
						{@const kind = errorKind(h.error)}
						<span data-testid="host-error"
							><Badge tone="danger">{#if FLEET.errorLabel(kind)}{FLEET.errorLabel(kind)}{:else}<Ltr text={kind || '?'} />{/if}</Badge></span
						>
					{/if}
					{#if s.stale}
						<span data-testid="host-stale"
							><Badge tone="warning">{FLEET.silent}{#if s.age}: {s.age}{/if}</Badge></span
						>
					{/if}
				</div>
				{#if !h.received_at}
					<p class="muted" data-testid="last-healthy">{FLEET.noReportYet}</p>
				{:else if !h.ok}
					<p class="muted" data-testid="last-healthy">
						{#if h.last_ok_at}{FLEET.lastHealthy}: {jalali(h.last_ok_at)} ({ageOf(h.last_ok_at)}){:else}{FLEET.neverHealthy}{/if}
					</p>
				{/if}
				{#if r}
					<p class="muted">
						{FLEET.disk}:
						<span data-testid="disk"
							>{#if r.disk_free_bytes === 0}<Badge tone="warning">{diskText(0)}</Badge>{:else}{diskText(r.disk_free_bytes)}{/if}</span
						>
						{#if r.offsite}· {FLEET.offsiteSent}: {jalali(r.offsite.sent_at)}{/if}
					</p>
					{#if r.sites.length === 0}
						<p class="muted">{FLEET.noSites}</p>
					{:else}
						{@const current = isCurrent(h, s.stale)}
						<div class="scroll" class:dimmed={!current} data-testid={current ? 'sites' : 'sites-dimmed'}>
							<table>
								<thead>
									<tr>
										<th>{FLEET.cols.site}</th>
										<th>{FLEET.cols.domain}</th>
										<th>{FLEET.cols.version}</th>
										<th>{FLEET.cols.ready}</th>
										<th>{FLEET.cols.backup}</th>
										<th>{FLEET.cols.offsite}</th>
									</tr>
								</thead>
								<tbody>
									{#each r.sites as site (site.site)}
										<tr>
											<td><Ltr text={site.site} /></td>
											<td><Ltr text={site.domain} /></td>
											<td>{#if site.version}<Ltr text={site.version} />{:else}{FLEET.none}{/if}</td>
											<td>
												<Badge tone={!current ? 'neutral' : site.ready ? 'success' : 'danger'}
													>{site.ready ? FLEET.ready : FLEET.notReady}</Badge
												>
											</td>
											<td>
												{#if site.newest_backup_at}{jalali(site.newest_backup_at)} ({ageOf(site.newest_backup_at)}){:else}{FLEET.none}{/if}
											</td>
											<td>{r.offsite ? (r.offsite.sites.includes(site.site) ? FLEET.has : FLEET.hasNot) : FLEET.none}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<style>
	.hosts {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-gap-stack);
	}
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.muted {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.scroll {
		overflow-x: auto;
	}
	.dimmed {
		opacity: 0.6;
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
