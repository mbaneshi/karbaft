<script lang="ts">
	import { WORDS } from '../../routes/fleet/words';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { fleetStatus, listSiteRequests, type FleetStatus, type HostRow, type SiteStatus } from '$lib/api/fleet';
	import { createEntity, listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { FLEET, REQUESTS, ageText, diskText, errorKind } from '$lib/messages/fleet';
	import { careLines, careRank } from '$lib/view/care';
	import SiteCare from '../../routes/fleet/SiteCare.svelte';
	import SiteUse from '../../routes/fleet/SiteUse.svelte';

	/** A whole piece: the heading is the document's (`lib/screens/fleet-sites.json`). */
	let {
		statusOf = fleetStatus,
		requestsOf = listSiteRequests,
		entities = listEntities,
		create = createEntity,
		modulesOf = modules
	}: { statusOf?: typeof fleetStatus; requestsOf?: typeof listSiteRequests; entities?: typeof listEntities; create?: typeof createEntity; modulesOf?: typeof modules } = $props();

	let status = $state<FleetStatus | null>(null);
	let loadError = $state('');
	/** With the module off there is no status address; the list of modules says why. */
	let off = $state(false);
	/** The clock, read once per load so a render is deterministic (tests fake `Date`). */
	let now = $state(Date.now());

	async function load() {
		loadError = '';
		off = false;
		try {
			status = await statusOf();
			now = Date.now();
		} catch (e) {
			if (e instanceof Problem && e.status === 404) {
				const all = await modulesOf({ fresh: true }).catch(() => []);
				off = all.some((m) => m.id === 'fleet' && !m.enabled);
			}
			if (!off) loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	type Customer = { id: string; brand: string; domainExpiresOn?: string; businessId?: string };

	/** The known customer records by `site_id` (scoped to the host so two hosts may reuse an id). */
	let records = $state<Record<string, Customer> | null>(null);
	let registryError = $state(false);
	/** Business names by id, for the records that name one: an operator knows clients, not site ids. */
	let clients = $state<Record<string, string>>({});
	let creating = $state('');
	let createError = $state('');
	const key = (host: string, site: string) => `${host}\u0000${site}`;

	async function loadRecords() {
		try {
			const out: Record<string, Customer> = {};
			let after: string | undefined;
			do {
				const page = await entities('fleet_customer_site', { limit: 200, after });
				for (const it of page.items) {
					const d = it.data as Record<string, unknown>;
					out[key(String(d.host_id), String(d.site_id))] = {
						id: it.id,
						brand: String(d.brand ?? 'karbaft'),
						domainExpiresOn: typeof d.domain_expires_on === 'string' ? d.domain_expires_on : undefined,
						businessId: typeof d.business_id === 'string' ? d.business_id : undefined
					};
				}
				after = page.next ?? undefined;
			} while (after);
			records = out;
			registryError = false;
			if (Object.values(out).some((r) => r.businessId)) loadClients();
		} catch {
			records = null;
			registryError = true;
		}
	}

	/** Names are a help, not the report: without them (no CRM, a failed read) the rows stand as they are. */
	async function loadClients() {
		try {
			const out: Record<string, string> = {};
			let after: string | undefined;
			do {
				const page = await entities('crm_business', { limit: 200, after });
				for (const it of page.items) out[it.id] = String((it.data as Record<string, unknown>).name ?? '');
				after = page.next ?? undefined;
			} while (after);
			clients = out;
		} catch {
			clients = {};
		}
	}

	/** Sites made from a request; the others were made by hand. Null until read. */
	let requested = $state<Set<string> | null>(null);
	async function loadRequested() {
		try {
			requested = new Set((await requestsOf()).items.map((r) => key(r.data.host_id, r.data.site)));
		} catch {
			requested = null;
		}
	}

	/** One click: the record, prefilled from what the host reported. The brand starts as karbaft; edit it in the record. */
	async function register(host: string, s: SiteStatus) {
		creating = key(host, s.site);
		createError = '';
		try {
			await create('fleet_customer_site', { site_id: s.site, host_id: host, brand: 'karbaft', domain: s.domain });
			await loadRecords();
		} catch {
			createError = FLEET.registerFailed;
		} finally {
			creating = '';
		}
	}

	/** Only a plain host name becomes a link: the report is data from a host, never trusted as a URL. */
	const SAFE_HOST = /^(?=.{1,253}$)([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z0-9-]{2,}$/i;
	const siteUrl = (domain: string) => (SAFE_HOST.test(domain) ? `https://${domain}` : null);

	$effect(() => {
		load();
		loadRecords();
		loadRequested();
	});

	const ageOf = (iso: string) => ageText((now - new Date(iso).getTime()) / 1000);

	/** Last-ok sites are only a memory when the host is failing or silent: dim them, no green or red. */
	const isCurrent = (h: HostRow, stale: boolean) => h.ok && !stale;

	/**
	 * A host's sites with what each needs, the ones that need a person first.
	 * A report that is only a memory says nothing about today: no lines.
	 */
	function rows(h: HostRow, current: boolean) {
		const report = h.report!;
		return report.sites
			.map((site) => {
				const expires = records?.[key(h.host_id, site.site)]?.domainExpiresOn;
				return { site, lines: current ? careLines(site, report, expires, now) : [] };
			})
			.sort((a, b) => careRank(b.lines) - careRank(a.lines));
	}

	/** Silent: no healthy report within the window (or never one). Distinct from a poll error. */
	function silence(h: HostRow, afterSecs: number): { stale: boolean; age: string } {
		if (!h.last_ok_at) return { stale: true, age: '' };
		const secs = (now - new Date(h.last_ok_at).getTime()) / 1000;
		return { stale: secs > afterSecs, age: ageText(secs) };
	}
</script>

{#if off}
	<p role="alert" data-testid="module-off">{WORDS.moduleOff}</p>
{:else if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !status}
	<Skeleton lines={4} />
{:else if status.hosts.length === 0}
	<div data-testid="empty"><EmptyState title={FLEET.empty} text={FLEET.emptyText} icon="map-pin" /></div>
{:else}
	{#if registryError}<div data-testid="registry-error"><ErrorPanel message={FLEET.registryError} onretry={loadRecords} /></div>{/if}
	{#if createError}<p role="alert" class="muted">{createError}</p>{/if}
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
										<th>{FLEET.cols.status}</th>
										<th>{FLEET.cols.customer}</th>
										<th>{FLEET.cols.backup}</th>
										<th>{FLEET.cols.offsite}</th>
										<th>{FLEET.cols.use}</th>
									</tr>
								</thead>
								<tbody>
									{#each rows(h, current) as { site, lines } (site.site)}
										{@const url = siteUrl(site.domain)}
										{@const rec = records?.[key(h.host_id, site.site)]}
										{@const worst = careRank(lines)}
										<tr>
											<td>
												<div class="stack">
													{#if rec?.businessId && clients[rec.businessId]}
														<strong data-testid="client">{clients[rec.businessId]}</strong>
													{/if}
													{#if url}
														<a href={url} target="_blank" rel="noopener noreferrer"><Ltr text={site.domain} /></a>
														<a class="sub" href="{url}/admin" target="_blank" rel="noopener noreferrer">{FLEET.openAdmin}</a>
													{:else}
														<Ltr text={site.domain} />
													{/if}
													<span class="muted"><Ltr text={site.site} /></span>
													{#if requested && !requested.has(key(h.host_id, site.site))}<span class="muted">{REQUESTS.domain.byHand}</span>{/if}
												</div>
											</td>
											<td>
												<div class="stack">
													<!-- The first word is the worst one; readiness then moves to the small line. -->
													{#if worst > 0}
														<span data-testid="site-state"
															><Badge tone={worst === 2 ? 'danger' : 'warning'}>{worst === 2 ? FLEET.needsPerson : FLEET.needsLook}</Badge></span
														>
													{:else}
														<span data-testid="site-state"
															><Badge tone={!current ? 'neutral' : site.ready ? 'success' : 'danger'}
																>{site.ready ? FLEET.statusUp : FLEET.statusDown}</Badge
															></span
														>
													{/if}
													{#if !current}<span class="muted">{FLEET.statusUnknown}</span>{/if}
													<span class="muted"
														>{#if worst > 0}<span>{site.ready ? FLEET.statusUp : FLEET.statusDown}</span>{' · '}{/if}{FLEET.version}: {#if site.version}<Ltr text={site.version} />{:else}{FLEET.none}{/if}</span
													>
													<SiteCare {lines} />
												</div>
											</td>
											<td>
												{#if rec}
													<div class="stack">
														<Badge tone="info">{FLEET.brands[rec.brand] ?? rec.brand}</Badge>
														<a class="sub" href="/e/fleet_customer_site/{rec.id}">{FLEET.editRecord}</a>
													</div>
												{:else if records}
													<div class="stack">
														<span title={FLEET.unregisteredHint}><Badge tone="warning">{FLEET.unregistered}</Badge></span>
														<Button
															variant="secondary"
															disabled={creating === key(h.host_id, site.site)}
															onclick={() => register(h.host_id, site)}>{FLEET.register}</Button
														>
													</div>
												{:else}
													{FLEET.none}
												{/if}
											</td>
											<td>
												{#if site.newest_backup_at}{jalali(site.newest_backup_at)} ({ageOf(site.newest_backup_at)}){:else}{FLEET.none}{/if}
											</td>
											<td>{r.offsite ? (r.offsite.sites.includes(site.site) ? FLEET.has : FLEET.hasNot) : FLEET.none}</td>
											<td><SiteUse host={h.host_id} {site} today={h.today?.[site.site]} /></td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
						{#if r.sites.some((x) => x.usage)}<p class="muted">{FLEET.use.note}</p>{/if}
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
	.stack {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.25rem;
	}
	.sub {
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
