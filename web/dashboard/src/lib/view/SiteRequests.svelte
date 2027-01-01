<script lang="ts">
	import { tick } from 'svelte';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { attachDemo } from '$lib/api/crm';
	import { getEntity, updateEntity } from '$lib/api/entities';
	import { fleetStatus, listSiteRequests, requestSite, siteAction, type SiteRequest } from '$lib/api/fleet';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import Checkbox from '$lib/components/Checkbox.svelte';
	import Combobox from '$lib/components/Combobox.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import Select from '$lib/components/Select.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { toasts } from '$lib/components/toast.svelte';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { REQUESTS, stateTone } from '$lib/messages/fleet';
	import {
		CITIES,
		DETAIL_FIELDS,
		DETAIL_MAX,
		PACKS,
		checkSite,
		demoUrl,
		detailOk,
		detailsToSend,
		latinOnly,
		looksOf,
		normalMobile,
		prefillFromQuery,
		suggestSite,
		type DetailField
	} from '../../routes/fleet/requests/form';
	import DomainDialog from '../../routes/fleet/requests/DomainDialog.svelte';
	import PickCards from '../../routes/fleet/requests/PickCards.svelte';
	import { previewOf } from '../../routes/fleet/requests/previews';

	/** A whole piece: the heading is the document's (`lib/screens/fleet-requests.json`). */
	let {
		listOf = listSiteRequests,
		statusOf = fleetStatus,
		attach = attachDemo,
		readEntity = getEntity,
		saveEntity = updateEntity,
		ask = requestSite,
		command = siteAction
	}: { listOf?: typeof listSiteRequests; statusOf?: typeof fleetStatus; attach?: typeof attachDemo; readEntity?: typeof getEntity; saveEntity?: typeof updateEntity; ask?: typeof requestSite; command?: typeof siteAction } = $props();

	type Row = { id: string; version: number; data: SiteRequest };

	let rows = $state<Row[] | null>(null);
	let hosts = $state<string[]>([]);
	/** Site names already in use: earlier requests (not failed) and every host's sites. */
	let taken = $state<string[]>([]);
	let loadError = $state('');
	/** The operator typed a site name: stop suggesting one from the business name. */
	let siteEdited = $state(false);
	// «ساخت دمو» from an opportunity: the form starts filled, read once at init so the
	// city combobox mounts with its value (it reads it only at mount).
	const prefill = prefillFromQuery(page.url.searchParams);
	let cityQuery = $state(prefill.city);

	let site = $state('');
	let pack = $state(prefill.pack);
	let businessName = $state(prefill.business);
	let city = $state(prefill.city);
	let phone = $state('');
	/** One of the pack's looks; empty = the pack as written. */
	let look = $state('');
	/** What the site is; asked with no default. */
	let purpose = $state<'' | 'sample' | 'client'>('');
	/** Fill a sample site with the pack's made-up rows. */
	let sampleData = $state(true);
	/** The business's own colours, `#RRGGBB`; empty = the pack's. */
	let primaryColor = $state('');
	let accentColor = $state('');
	/** What the site shows about the business, each optional. None is the owner's mobile above. */
	const blankDetails = (): Record<DetailField, string> => ({
		public_phone: '',
		public_mobile: '',
		address: '',
		map_link: '',
		instagram: '',
		hours: '',
		tagline: ''
	});
	let details = $state(blankDetails());
	let detailsOpen = $state(false);
	let hostId = $state('');
	let consent = $state(false);
	/** The opportunity this demo is for (`?opp=`); the operator still types his own mobile and ticks consent. */
	let opp = $state<string | null>(prefill.opp);
	let zone = $state<string | null>(null);
	/** «ساخت دمو» on a visitor's message (`?lead=`): only the id is in the address. */
	const asked = page.url.searchParams.get('lead') ?? '';
	const leadParam = /^[A-Za-z0-9_-]{1,64}$/.test(asked) ? asked : null;
	/** The lead the form is being filled from, and what the visitor wrote. */
	let fromLead = $state<{ id: string; message: string; version: number; data: Record<string, unknown> } | null>(null);
	let leadNotice = $state('');
	let leadHandled = false;
	/** The row a link points at (`?request=`, or the one already made from a lead). */
	let focusId = $state(page.url.searchParams.get('request'));
	/** Why an accepted request would wait (`zone`, `sms`); empty when nothing blocks a build. */
	let blockers = $state<string[]>([]);
	let errors = $state<Record<string, string>>({});
	let formError = $state('');
	let saving = $state(false);
	let busy = $state('');

	/**
	 * With the control room switched off the list says the module is off and the status says only
	 * "not found"; whichever came first used to be shown. Asks the status again and names it.
	 */
	async function switchedOff(): Promise<Problem | null> {
		const why = await statusOf().then(
			() => null,
			(e) => e
		);
		return why instanceof Problem && why.code === 'not_found'
			? new Problem({ status: 404, title: why.title, detail: why.detail, code: 'module.disabled' })
			: null;
	}

	async function load() {
		loadError = '';
		try {
			const [list, status] = await Promise.all([listOf(), statusOf()]).catch(async (first) => {
				throw (await switchedOff()) ?? first;
			});
			rows = list.items;
			zone = status.zone ?? null;
			blockers = status.provision_blockers ?? [];
			hosts = status.hosts.map((h) => h.host_id);
			taken = [
				...list.items.filter((r) => r.data.state !== 'failed').map((r) => r.data.site),
				...status.hosts.flatMap((h) => h.report?.sites.map((s) => s.site) ?? [])
			];
			if (!hostId && hosts.length > 0) hostId = hosts[0];
			if (leadParam && !leadHandled) {
				leadHandled = true;
				await fillFromLead(leadParam);
			}
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		load();
	});

	/** A lead makes one request: a second press shows that one instead. */
	async function fillFromLead(id: string) {
		const made = rows?.find(
			(r) =>
				r.data.lead_id === id &&
				(r.data.state !== 'failed' || r.data.holds_name || RETRYABLE.includes(r.data.failed_step ?? ''))
		);
		if (made) {
			focusId = made.id;
			leadNotice = REQUESTS.leadUsed;
			return;
		}
		try {
			const lead = await readEntity('lead', id);
			businessName = String(lead.data.name ?? '').slice(0, 100);
			phone = String(lead.data.phone ?? '');
			fromLead = { id, message: String(lead.data.message ?? ''), version: lead.version, data: lead.data };
		} catch {
			leadNotice = REQUESTS.leadUnread;
		}
	}

	// Scrolls to the pointed row once, when it is on the page.
	let scrolled = false;
	$effect(() => {
		if (scrolled || !focusId || !rows?.some((r) => r.id === focusId)) return;
		scrolled = true;
		const id = focusId;
		tick().then(() => document.getElementById(`request-${id}`)?.scrollIntoView?.({ block: 'center' }));
	});

	/** How often the rows are read again while a host is working. */
	const REFRESH_MS = 3000;
	/** The build's steps as a person counts them. */
	const BUILD_STEPS = ['queued', 'provisioned', 'pack_applied', 'owner_created', 'ready'] as const;
	/** How many of them the host has finished; `allocated` is still the queue. */
	const stepsDone = (step: string | null | undefined) =>
		BUILD_STEPS.indexOf((step === 'allocated' ? 'queued' : step) as (typeof BUILD_STEPS)[number]) + 1;

	let hidden = $state(typeof document !== 'undefined' && document.visibilityState === 'hidden');
	$effect(() => {
		const onVisibility = () => (hidden = document.visibilityState === 'hidden');
		document.addEventListener('visibilitychange', onVisibility);
		return () => document.removeEventListener('visibilitychange', onVisibility);
	});
	const moving = $derived(
		rows?.some(
			(r) =>
				(r.data.state === 'accepted' && blockers.length === 0) ||
				['provisioning', 'suspending', 'resuming', 'connecting'].includes(r.data.state)
		) ?? false
	);
	$effect(() => {
		if (!moving || hidden) return;
		// The rows only, and quietly: the form and the page stay as they are.
		const t = setInterval(async () => {
			try {
				rows = (await listOf()).items;
			} catch {
				/* the next round asks again */
			}
		}, REFRESH_MS);
		return () => clearInterval(t);
	});

	// The site name follows the business name until the operator types one.
	$effect(() => {
		const suggested = suggestSite(businessName);
		if (!siteEdited) site = suggested;
	});
	const siteState = $derived(checkSite(site, taken));
	const siteError = $derived(
		site.trim() === '' || siteState === 'ok' || siteState === 'empty' ? undefined : REQUESTS.siteChecks[siteState]
	);
	const mobileOk = $derived(phone.trim() === '' || normalMobile(phone) !== null);
	const nameWarning = $derived(latinOnly(businessName) ? REQUESTS.latinName : undefined);
	const packOptions = $derived(
		PACKS.map((p) => ({
			value: p.id,
			label: p.label,
			about: p.about,
			preview: previewOf(base, p.id)
		}))
	);
	const looks = $derived(looksOf(pack));
	const lookOptions = $derived([
		{ value: '', label: REQUESTS.lookDefault, preview: previewOf(base, pack) },
		...looks.map((l) => ({ value: l.id, label: l.label, about: l.about, preview: previewOf(base, pack, l.id) }))
	]);
	// A look belongs to its pack: another pack starts from its own default.
	$effect(() => {
		if (look && !looks.some((l) => l.id === look)) look = '';
	});
	/** The message under a detail that is not in the form the server takes. */
	const detailError = (f: DetailField) => errors[f] ?? (detailOk(f, details[f]) ? undefined : REQUESTS.detailErrors[f]);
	const cityOptions = $derived.by(() => {
		const q = cityQuery.trim();
		const found = (q ? CITIES.filter((c) => c.includes(q)) : CITIES).slice(0, 50).map((c) => ({ value: c, label: c }));
		return q && !CITIES.includes(q) ? [...found, { value: q, label: REQUESTS.otherCity(q) }] : found;
	});

	/** Field errors by field name, from the command's `error_codes` (pointers like `/phone`). */
	function fieldErrors(p: Problem): Record<string, string> {
		const out: Record<string, string> = {};
		for (const [ptr, code] of Object.entries(p.error_codes ?? {})) {
			const field = ptr.replace(/^\/(data\/)?/, '');
			out[field || 'form'] =
				REQUESTS.fieldCodes[code as string] ?? REQUESTS.detailErrors[field] ?? fieldMessage(code as string);
		}
		// A refused detail is shown where it was typed.
		if (DETAIL_FIELDS.some((f) => out[f])) detailsOpen = true;
		return out;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		errors = {};
		formError = '';
		const mobile = normalMobile(phone);
		const local: Record<string, string> = {};
		if (siteState !== 'ok') local.site = REQUESTS.siteChecks[siteState];
		if (!mobile) local.phone = REQUESTS.fieldCodes.phone;
		if (!city.trim()) local.city = REQUESTS.cityRequired;
		if (!businessName.trim()) local.business_name = REQUESTS.businessRequired;
		if (!purpose) local.purpose = REQUESTS.purposeRequired;
		if (!consent) local.consent = REQUESTS.fieldCodes.consent;
		for (const f of DETAIL_FIELDS) if (!detailOk(f, details[f])) local[f] = REQUESTS.detailErrors[f];
		if (Object.keys(local).length > 0) {
			errors = local;
			if (DETAIL_FIELDS.some((f) => local[f])) detailsOpen = true;
			return;
		}
		saving = true;
		try {
			const requested = site.trim();
			await ask({
				site: requested,
				pack: pack.trim(),
				business_name: businessName.trim(),
				city: city.trim(),
				...detailsToSend(details),
				...(look ? { look } : {}),
				purpose: purpose || undefined,
				sample_data: purpose === 'sample' && sampleData,
				...(primaryColor.trim() ? { primary_color: primaryColor.trim() } : {}),
				...(accentColor.trim() ? { accent_color: accentColor.trim() } : {}),
				phone: mobile ?? phone.trim(),
				...(fromLead ? { lead_id: fromLead.id } : {}),
				consent,
				host_id: hostId
			});
			toasts.show(REQUESTS.created, 'success');
			// Only after the request exists: a failed request attaches nothing.
			const url = opp ? demoUrl(requested, zone) : null;
			if (opp && !url) formError = REQUESTS.noZone;
			else if (opp && url) {
				try {
					await attach(opp, url);
					toasts.show(REQUESTS.attached, 'success');
				} catch {
					formError = REQUESTS.attachFailed;
				}
			}
			opp = null;
			// The same press handles the message: it leaves the home list.
			if (fromLead && fromLead.data.status === 'new') {
				try {
					await saveEntity('lead', fromLead.id, { ...fromLead.data, status: 'contacted' }, fromLead.version);
				} catch {
					formError = REQUESTS.leadNotMarked;
				}
			}
			fromLead = null;
			site = businessName = city = phone = cityQuery = look = '';
			purpose = '';
			sampleData = true;
			primaryColor = accentColor = '';
			details = blankDetails();
			detailsOpen = false;
			siteEdited = false;
			consent = false;
			await load();
		} catch (err) {
			if (err instanceof Problem) {
				errors = fieldErrors(err);
				if (errors.lead_id) formError = errors.lead_id;
				else if (Object.keys(errors).length === 0) formError = problemMessage(err);
			} else formError = NETWORK_ERROR;
		} finally {
			saving = false;
		}
	}

	/** `RETRYABLE_STEPS` in the fleet module. */
	const RETRYABLE = [
		'host_old',
		'refused',
		'host',
		'host_later',
		'stopped_waiting',
		'host_config',
		'preflight',
		'old_pack',
		'old_release',
		'allocated',
		'provisioned',
		'pack_applied',
		'owner_created',
		'ready'
	];

	/** `STOP_AFTER` in the fleet module. */
	const STOP_AFTER_MS = 60 * 60 * 1000;
	const canStop = (r: SiteRequest) =>
		(r.state === 'accepted' || r.state === 'provisioning' || r.state === 'connecting') &&
		!!r.waiting &&
		!!r.since &&
		Date.now() - Date.parse(r.since) >= STOP_AFTER_MS;

	async function act(verb: 'accept' | 'retry' | 'stop_waiting' | 'suspend' | 'resume', id: string) {
		busy = `${verb}:${id}`;
		try {
			await command(verb, id);
			toasts.show({ accept: REQUESTS.accepted, retry: REQUESTS.retried, stop_waiting: REQUESTS.stopped, suspend: REQUESTS.suspended, resume: REQUESTS.resumed }[verb], 'success');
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

<section class="card" aria-labelledby="new-request">
	<h2 id="new-request">{REQUESTS.formTitle}</h2>
	{#if leadNotice}<p class="muted" role="status">{leadNotice}</p>{/if}
	{#if fromLead}
		<div class="lead" data-testid="from-lead">
			<strong>{REQUESTS.fromLead}</strong>
			{#if fromLead.message}<blockquote>{fromLead.message}</blockquote>{/if}
			<span class="muted">{REQUESTS.leadHint}</span>
		</div>
	{/if}
	<form onsubmit={submit} novalidate data-testid="request-form">
		<PickCards id="rq-pack" legend={REQUESTS.pack} hint={REQUESTS.packHint} options={packOptions} bind:value={pack} error={errors.pack} required first={4} />
		{#if looks.length > 0 || errors.look}
			<PickCards id="rq-look" legend={REQUESTS.look} hint={REQUESTS.lookHint} options={lookOptions} bind:value={look} error={errors.look} />
		{/if}
		<div class="grid">
			<TextField
				id="rq-business"
				label={REQUESTS.businessName}
				hint={nameWarning}
				bind:value={businessName}
				error={errors.business_name}
				required
				maxlength={100}
			/>
			<TextField
				id="rq-site"
				label={REQUESTS.site}
				hint={siteState === 'ok' ? REQUESTS.siteFree : REQUESTS.siteHint}
				bind:value={site}
				oninput={() => (siteEdited = true)}
				error={errors.site ?? siteError}
				required
				dir="ltr"
				autocomplete="off"
			/>
			<Combobox
				id="rq-city"
				label={REQUESTS.city}
				hint={REQUESTS.cityHint}
				options={cityOptions}
				bind:value={city}
				onsearch={(q, closed) => {
					// What is typed counts as the city (a city not in the list too); a pick replaces it.
					// Closing the list only starts the search over.
					cityQuery = q;
					if (!closed) city = q.trim();
				}}
				error={errors.city}
				required
			/>
			<TextField
				id="rq-phone"
				label={REQUESTS.phone}
				hint={REQUESTS.phoneHint}
				type="tel"
				bind:value={phone}
				error={errors.phone ?? (mobileOk ? undefined : REQUESTS.fieldCodes.phone)}
				required
				dir="ltr"
				inputmode="tel"
				placeholder="09xxxxxxxxx"
			/>
			<Select
				id="rq-host"
				label={REQUESTS.host}
				options={hosts.map((h) => ({ value: h, label: h }))}
				bind:value={hostId}
				error={errors.host_id ?? (hosts.length === 0 && rows ? REQUESTS.noHost : undefined)}
				required
			/>
		</div>
		<details class="more" bind:open={detailsOpen} data-testid="site-details">
			<summary>{REQUESTS.detailsTitle}</summary>
			<p class="note">{REQUESTS.detailsIntro}</p>
			<div class="grid">
				<TextField
					id="rq-public-phone"
					label={REQUESTS.publicPhone}
					hint={REQUESTS.publicPhoneHint}
					type="tel"
					bind:value={details.public_phone}
					error={detailError('public_phone')}
					dir="ltr"
					inputmode="tel"
					maxlength={DETAIL_MAX.public_phone}
				/>
				<TextField
					id="rq-public-mobile"
					label={REQUESTS.publicMobile}
					hint={REQUESTS.publicMobileHint}
					type="tel"
					bind:value={details.public_mobile}
					error={detailError('public_mobile')}
					dir="ltr"
					inputmode="tel"
					maxlength={DETAIL_MAX.public_mobile}
				/>
				<TextField id="rq-address" label={REQUESTS.address} bind:value={details.address} error={detailError('address')} maxlength={DETAIL_MAX.address} />
				<TextField
					id="rq-map"
					label={REQUESTS.mapLink}
					hint={REQUESTS.mapLinkHint}
					bind:value={details.map_link}
					error={detailError('map_link')}
					dir="ltr"
					inputmode="url"
					maxlength={DETAIL_MAX.map_link}
				/>
				<TextField
					id="rq-instagram"
					label={REQUESTS.instagram}
					hint={REQUESTS.instagramHint}
					bind:value={details.instagram}
					error={detailError('instagram')}
					dir="ltr"
					autocomplete="off"
					maxlength={DETAIL_MAX.instagram}
				/>
				<TextField
					id="rq-hours"
					label={REQUESTS.hours}
					hint={REQUESTS.hoursHint}
					bind:value={details.hours}
					error={detailError('hours')}
					maxlength={DETAIL_MAX.hours}
				/>
				<TextField
					id="rq-tagline"
					label={REQUESTS.tagline}
					hint={REQUESTS.taglineHint}
					bind:value={details.tagline}
					error={detailError('tagline')}
					maxlength={DETAIL_MAX.tagline}
				/>
			</div>
		</details>
		{#if opp}<p class="note" data-testid="from-opportunity">{REQUESTS.fromOpportunity}</p>{/if}
		{#if blockers.length > 0}
			<div class="blocked" role="status" data-testid="blocked-form">
				<p>{REQUESTS.blockedForm}</p>
				<ul>
					{#each blockers as b (b)}
						<li>
							{REQUESTS.blockers[b] ?? b}
							{#if b === 'zone'}<a href="{base}/settings/control_room">{REQUESTS.fixZone}</a>{/if}
						</li>
					{/each}
				</ul>
			</div>
		{/if}
		<TextField id="rq-primary" label={REQUESTS.primaryColor} hint={REQUESTS.colorHint} bind:value={primaryColor} error={errors.primary_color} />
		<TextField id="rq-accent" label={REQUESTS.accentColor} hint={REQUESTS.colorHint} bind:value={accentColor} error={errors.accent_color} />
		<fieldset class="purpose" aria-describedby={errors.purpose ? 'rq-purpose-error' : undefined}>
			<legend>{REQUESTS.purpose}</legend>
			{#each ['sample', 'client'] as const as p (p)}
				<label><input type="radio" name="purpose" value={p} bind:group={purpose} required />{REQUESTS.purposes[p]}</label>
			{/each}
			{#if errors.purpose}<p class="error" role="alert" id="rq-purpose-error">{errors.purpose}</p>{/if}
		</fieldset>
		{#if purpose === 'sample'}
			<Checkbox id="rq-sample" label={REQUESTS.sampleData} bind:checked={sampleData} />
		{/if}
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
						<tr id="request-{r.id}" class:focused={focusId === r.id} aria-current={focusId === r.id ? 'true' : undefined}>
							<td data-label={REQUESTS.cols.site}><Ltr text={r.data.site} /></td>
							<td data-label={REQUESTS.cols.business}>
								{r.data.business_name}
								{#if r.data.purpose}<span class="muted">{REQUESTS.purposes[r.data.purpose]}</span>{/if}
							</td>
							<td data-label={REQUESTS.cols.city}>{r.data.city}</td>
							<td data-label={REQUESTS.cols.state}>
								<Badge tone={stateTone(st)}>{REQUESTS.states[st] ?? st}</Badge>
								{#if st === 'ready' && r.data.domain}<span class="muted">{REQUESTS.domain.certificate[r.data.certificate ?? 'waiting']}</span>{/if}
								{#if st === 'ready' && r.data.domain_error}<span class="muted">{REQUESTS.domain.errors[r.data.domain_error] ?? r.data.domain_error}</span>{/if}
								{#if st === 'provisioning' || (st === 'accepted' && blockers.length === 0)}
									<ol class="steps" aria-label={REQUESTS.buildSteps}>
										{#each BUILD_STEPS as step, i (step)}
											{@const done = i < stepsDone(r.data.job_step)}
											<li class:done>
												<span aria-hidden="true">{done ? '✓' : '○'}</span>
												{REQUESTS.steps[step]}
												{#if done}<span class="visually-hidden">{REQUESTS.stepDone}</span>{/if}
											</li>
										{/each}
									</ol>
								{/if}
								{#if (st === 'accepted' || st === 'provisioning' || st === 'connecting') && r.data.waiting}
									<span class="muted" role="status">{st === 'connecting' ? REQUESTS.domain.waiting : REQUESTS.waitingWhy[r.data.waiting]}</span>
									{#if canStop(r.data)}<span class="muted">{st === 'connecting' ? REQUESTS.domain.stopHint : REQUESTS.stopHint}</span>{/if}
								{/if}
								{#if st === 'failed' && r.data.failed_step}
									{#if REQUESTS.failedWhy[r.data.failed_step]}
										<span class="muted">{REQUESTS.failedWhy[r.data.failed_step]}</span>
									{:else}
										<span class="muted">{REQUESTS.failedAt}: <Ltr text={r.data.failed_step} /></span>
									{/if}
									{#if r.data.failed_reason}
										<small class="muted said" data-testid="failed-reason">{REQUESTS.serverSaid} <span class="said-line" dir="ltr"><Ltr text={r.data.failed_reason} /></span></small>
									{/if}
								{/if}
								{#if st === 'link_failed'}<span class="muted">{REQUESTS.linkFailedHint}</span>{/if}
								{#if st === 'accepted' && blockers.length > 0}
									<span class="muted" data-testid="blocked-row">
										{REQUESTS.blockedRow}
										{#each blockers as b (b)}
											{REQUESTS.blockers[b] ?? b}
											{#if b === 'zone'}<a href="{base}/settings/control_room">{REQUESTS.fixZone}</a>{/if}
										{/each}
									</span>
								{/if}
							</td>
							<td class="actions" data-label={REQUESTS.cols.actions}>
								{#if st === 'requested'}
									<Button variant="primary" loading={busy === `accept:${r.id}`} onclick={() => act('accept', r.id)}>{REQUESTS.accept}</Button>
								{:else if canStop(r.data)}
									<Button loading={busy === `stop_waiting:${r.id}`} onclick={() => act('stop_waiting', r.id)}>{REQUESTS.stopWaiting}</Button>
								{:else if st === 'failed' && RETRYABLE.includes(r.data.failed_step ?? '')}
									<Button loading={busy === `retry:${r.id}`} onclick={() => act('retry', r.id)}>{REQUESTS.retry}</Button>
								{:else if st === 'ready' || st === 'link_failed'}
									{@const url = r.data.domain && r.data.certificate === 'ok' ? `https://${r.data.domain}` : demoUrl(r.data.site, zone)}
									{#if url}<a class="site-link" href={url} target="_blank" rel="noopener"><Ltr text={url.slice('https://'.length)} /></a>{/if}
									<Button loading={busy === `suspend:${r.id}`} onclick={() => act('suspend', r.id)}>{REQUESTS.suspend}</Button>
									{#if st === 'ready'}<div class="domain"><DomainDialog id={r.id} data={r.data} onchange={load} /></div>{/if}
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
	.lead {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		margin-block-end: var(--space-gap-stack);
	}
	.lead blockquote {
		margin: 0;
		padding-inline-start: var(--space-gap-stack);
		border-inline-start: 3px solid var(--color-border-strong);
		overflow-wrap: anywhere;
		white-space: pre-line;
	}
	tr.focused {
		outline: 2px solid var(--color-action-primary);
		outline-offset: -2px;
	}
	.site-link {
		display: inline-flex;
		align-items: center;
		min-height: var(--size-touch);
		margin-inline-end: var(--space-2);
		overflow-wrap: anywhere;
	}
	.said {
		display: block;
		max-inline-size: 36ch;
		overflow-wrap: anywhere;
	}
	.said-line {
		display: block;
		text-align: start;
	}
	.steps {
		list-style: none;
		margin: 0;
		padding: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.visually-hidden {
		position: absolute;
		inline-size: 1px;
		block-size: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
	.steps .done {
		color: var(--color-text-default);
	}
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
	.purpose {
		border: 0;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		column-gap: var(--space-gap-stack);
	}
	.purpose label {
		display: inline-flex;
		align-items: center;
		gap: var(--space-gap-inline);
		min-block-size: var(--size-touch);
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.more {
		border-block-start: 1px solid var(--color-border-default);
	}
	/* A list item, so the browser's own open/closed marker shows. */
	.more summary {
		padding-block: 0.75rem;
		cursor: pointer;
		font-weight: 600;
	}
	.more summary:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.more .grid {
		margin-block: var(--space-gap-stack);
	}
	.blocked {
		padding: var(--space-inset-card);
		border-inline-start: 4px solid var(--color-state-warning);
		font-size: var(--font-size-sm);
	}
	.blocked p,
	.blocked ul {
		margin: 0;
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
	/* On its own line: a third button beside the others squeezes the columns. */
	.domain {
		margin-block-start: var(--space-2);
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
		/* Everything a cell holds stays beside its label, one under the other. */
		td > :global(*) {
			grid-column: 2;
		}
		td::before {
			content: attr(data-label);
			color: var(--color-text-muted);
			font-weight: 600;
		}
		.domain {
			display: grid;
			margin-block-start: 0;
		}
		td.actions:empty,
		td.actions:not(:has(button)) {
			display: none;
		}
	}
</style>
