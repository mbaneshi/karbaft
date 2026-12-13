<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { fleetStatus, listSiteRequests, requestSite, siteAction, type SiteRequest } from '$lib/api/fleet';
	import {
		Badge,
		Button,
		Checkbox,
		EmptyState,
		ErrorPanel,
		Ltr,
		PageHeader,
		Select,
		Skeleton,
		TextField,
		toasts
	} from '$lib/components';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { REQUESTS, stateTone } from '$lib/messages/fleet';

	type Row = { id: string; version: number; data: SiteRequest };

	let rows = $state<Row[] | null>(null);
	let hosts = $state<string[]>([]);
	let loadError = $state('');

	let site = $state('');
	let pack = $state('professional');
	let businessName = $state('');
	let city = $state('');
	let phone = $state('');
	let hostId = $state('');
	let consent = $state(false);
	let errors = $state<Record<string, string>>({});
	let formError = $state('');
	let saving = $state(false);
	let busy = $state('');

	async function load() {
		loadError = '';
		try {
			const [list, status] = await Promise.all([listSiteRequests(), fleetStatus()]);
			rows = list.items;
			hosts = status.hosts.map((h) => h.host_id);
			if (!hostId && hosts.length > 0) hostId = hosts[0];
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		load();
	});

	/** Field errors by field name, from the command's `error_codes` (pointers like `/phone`). */
	function fieldErrors(p: Problem): Record<string, string> {
		const out: Record<string, string> = {};
		for (const [ptr, code] of Object.entries(p.error_codes ?? {})) {
			const field = ptr.replace(/^\/(data\/)?/, '');
			out[field || 'form'] = REQUESTS.fieldCodes[code as string] ?? fieldMessage(code as string);
		}
		return out;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		errors = {};
		formError = '';
		if (!consent) {
			errors = { consent: REQUESTS.fieldCodes.consent };
			return;
		}
		saving = true;
		try {
			await requestSite({
				site: site.trim(),
				pack: pack.trim(),
				business_name: businessName.trim(),
				city: city.trim(),
				phone: phone.trim(),
				consent,
				host_id: hostId
			});
			toasts.show(REQUESTS.created, 'success');
			site = businessName = city = phone = '';
			consent = false;
			await load();
		} catch (err) {
			if (err instanceof Problem) {
				errors = fieldErrors(err);
				if (Object.keys(errors).length === 0) formError = problemMessage(err);
			} else formError = NETWORK_ERROR;
		} finally {
			saving = false;
		}
	}

	async function act(verb: 'accept' | 'suspend' | 'resume', id: string) {
		busy = `${verb}:${id}`;
		try {
			await siteAction(verb, id);
			toasts.show({ accept: REQUESTS.accepted, suspend: REQUESTS.suspended, resume: REQUESTS.resumed }[verb], 'success');
			await load();
		} catch (err) {
			const codes = err instanceof Problem ? Object.values(err.error_codes ?? {}) : [];
			const msg =
				codes.length > 0
					? (REQUESTS.fieldCodes[codes[0] as string] ?? problemMessage(err as Problem))
					: err instanceof Problem
						? problemMessage(err)
						: NETWORK_ERROR;
			toasts.show(msg, 'danger');
		} finally {
			busy = '';
		}
	}
</script>

<PageHeader title={REQUESTS.title} description={REQUESTS.intro} />

<section class="card" aria-labelledby="new-request">
	<h2 id="new-request">{REQUESTS.formTitle}</h2>
	<form onsubmit={submit} novalidate data-testid="request-form">
		<div class="grid">
			<TextField id="rq-site" label={REQUESTS.site} hint={REQUESTS.siteHint} bind:value={site} error={errors.site} required dir="ltr" autocomplete="off" />
			<TextField id="rq-pack" label={REQUESTS.pack} hint={REQUESTS.packHint} bind:value={pack} error={errors.pack} required dir="ltr" />
			<TextField id="rq-business" label={REQUESTS.businessName} bind:value={businessName} error={errors.business_name} required maxlength={100} />
			<TextField id="rq-city" label={REQUESTS.city} bind:value={city} error={errors.city} required maxlength={100} />
			<TextField id="rq-phone" label={REQUESTS.phone} hint={REQUESTS.phoneHint} type="tel" bind:value={phone} error={errors.phone} required dir="ltr" />
			<Select
				id="rq-host"
				label={REQUESTS.host}
				options={hosts.map((h) => ({ value: h, label: h }))}
				bind:value={hostId}
				error={errors.host_id ?? (hosts.length === 0 && rows ? REQUESTS.noHost : undefined)}
				required
			/>
		</div>
		<Checkbox id="rq-consent" label={REQUESTS.consent} bind:checked={consent} />
		{#if errors.consent}<p class="error" role="alert">{errors.consent}</p>{/if}
		{#if formError || errors.form}<p class="error" role="alert">{formError || errors.form}</p>{/if}
		<div>
			<Button type="submit" variant="primary" loading={saving} disabled={hosts.length === 0}>{REQUESTS.submit}</Button>
		</div>
	</form>
</section>

<section aria-labelledby="request-list" class="list">
	<h2 id="request-list">{REQUESTS.listTitle}</h2>
	{#if loadError}
		<ErrorPanel message={loadError} onretry={load} />
	{:else if !rows}
		<Skeleton lines={3} />
	{:else if rows.length === 0}
		<div data-testid="empty"><EmptyState title={REQUESTS.empty} text={REQUESTS.emptyText} icon="plus" /></div>
	{:else}
		<div class="scroll">
			<table data-testid="requests">
				<thead>
					<tr>
						<th>{REQUESTS.cols.site}</th>
						<th>{REQUESTS.cols.business}</th>
						<th>{REQUESTS.cols.city}</th>
						<th>{REQUESTS.cols.state}</th>
						<th>{REQUESTS.cols.actions}</th>
					</tr>
				</thead>
				<tbody>
					{#each rows as r (r.id)}
						{@const st = r.data.state}
						<tr>
							<td data-label={REQUESTS.cols.site}><Ltr text={r.data.site} /></td>
							<td data-label={REQUESTS.cols.business}>{r.data.business_name}</td>
							<td data-label={REQUESTS.cols.city}>{r.data.city}</td>
							<td data-label={REQUESTS.cols.state}>
								<Badge tone={stateTone(st)}>{REQUESTS.states[st] ?? st}</Badge>
								{#if st === 'failed' && r.data.failed_step}
									<span class="muted">{REQUESTS.failedAt}: <Ltr text={r.data.failed_step} /></span>
								{/if}
								{#if st === 'link_failed'}<span class="muted">{REQUESTS.linkFailedHint}</span>{/if}
							</td>
							<td class="actions" data-label={REQUESTS.cols.actions}>
								{#if st === 'requested'}
									<Button variant="primary" loading={busy === `accept:${r.id}`} onclick={() => act('accept', r.id)}>{REQUESTS.accept}</Button>
								{:else if st === 'ready' || st === 'link_failed'}
									<Button loading={busy === `suspend:${r.id}`} onclick={() => act('suspend', r.id)}>{REQUESTS.suspend}</Button>
								{:else if st === 'suspended'}
									<Button loading={busy === `resume:${r.id}`} onclick={() => act('resume', r.id)}>{REQUESTS.resume}</Button>
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</section>

<style>
	.card,
	.list {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	form {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
		gap: var(--space-gap-stack);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
	.muted {
		display: block;
		margin-block-start: 0.25rem;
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
		vertical-align: top;
	}
	th {
		color: var(--color-text-muted);
		font-weight: 600;
	}
	.actions {
		white-space: nowrap;
	}
	/* A phone: one block per request, each cell under its column name. */
	@media (max-width: 40rem) {
		table,
		tbody,
		tr,
		td {
			display: block;
		}
		thead {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
		tr {
			padding-block: var(--space-gap-inline);
			border-block-end: 1px solid var(--color-border-default);
		}
		td {
			display: grid;
			grid-template-columns: 6rem 1fr;
			gap: var(--space-gap-inline);
			border: 0;
			padding-block: 0.25rem;
		}
		td::before {
			content: attr(data-label);
			color: var(--color-text-muted);
			font-weight: 600;
		}
		td.actions:empty,
		td.actions:not(:has(button)) {
			display: none;
		}
	}
</style>
