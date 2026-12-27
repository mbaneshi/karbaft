<script lang="ts">
	import { Problem } from '$lib/api';
	import {
		CONSENTS,
		LICENCES,
		PERM_ASSETS_CONSENT,
		getConsent,
		saveAsset,
		setConsent,
		type AssetData,
		type AssetRow,
		type Consent
	} from '$lib/api/assets';
	import { Button, Checkbox, NumberField, Select, Sheet, TextField, toasts } from '$lib/components';
	import { ASSETS } from '$lib/messages/assets';
	import { may } from '$lib/session.svelte';

	let {
		open = $bindable(false),
		row,
		name,
		others,
		onsaved
	}: {
		open: boolean;
		row: AssetRow | null;
		name: string;
		/** Other files to pair with, by their stored file id. */
		others: { id: string; label: string }[];
		onsaved: () => void;
	} = $props();

	const mayConsent = may(PERM_ASSETS_CONSENT);
	const licences = LICENCES.map((value) => ({ value, label: ASSETS.licences[value] }));
	const consents = CONSENTS.map((value) => ({ value, label: ASSETS.consents[value] }));

	let data = $state<AssetData>({ object_id: '' });
	let fx = $state<number | null>(null);
	let fy = $state<number | null>(null);
	let consent = $state<Consent>('not_needed');
	let note = $state('');
	let hosts = $state('');
	/** As read: consent is written only when it was read and then changed. */
	let consentRead = $state<string | null>(null);
	let error = $state('');
	let busy = $state(false);

	const percent = (v: number | null | undefined) => (v == null ? null : Math.round(v * 100));
	const consentNow = () => JSON.stringify([consent, note, hosts]);

	$effect(() => {
		const r = row;
		if (!r || !open) return;
		data = { ...r.data };
		fx = percent(r.data.focal_x);
		fy = percent(r.data.focal_y);
		error = '';
		consentRead = null;
		if (!mayConsent) return;
		getConsent(r.data.object_id).then(
			(c) => {
				consent = c.status;
				note = c.note;
				hosts = c.hosts.join('\n');
				consentRead = consentNow();
			},
			() => (error = ASSETS.failed)
		);
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!row) return;
		busy = true;
		error = '';
		try {
			await saveAsset(row, {
				...data,
				sort: data.sort ?? 0,
				source_url: data.source_url || null,
				pair_id: data.pair_id || null,
				focal_x: fx == null ? null : fx / 100,
				focal_y: fy == null ? null : fy / 100
			});
			if (consentRead !== null && consentNow() !== consentRead) {
				const list = hosts.split('\n').map((h) => h.trim()).filter(Boolean);
				await setConsent(row.data.object_id, { status: consent, note, hosts: list });
			}
			toasts.show(ASSETS.saved, 'success');
			open = false;
			onsaved();
		} catch (err) {
			error = err instanceof Problem && err.status === 409 ? ASSETS.conflict : ASSETS.failed;
		} finally {
			busy = false;
		}
	}
</script>

<Sheet bind:open title="{ASSETS.describe}: {name}">
	<form class="form" onsubmit={save}>
		<TextField id="asset-title" label={ASSETS.title} bind:value={() => data.title ?? '', (v) => (data.title = v)} maxlength={200} />
		<TextField id="asset-alt" label={ASSETS.alt} bind:value={() => data.alt ?? '', (v) => (data.alt = v)} maxlength={500} />
		{#if !data.alt?.trim()}<p class="hint" data-testid="alt-missing">{ASSETS.altMissing}</p>{/if}
		<TextField id="asset-tags" label={ASSETS.tags} hint={ASSETS.tagsHint} bind:value={() => data.tags ?? '', (v) => (data.tags = v)} maxlength={300} />
		<label class="area">{ASSETS.caption}<textarea rows="2" maxlength="1000" bind:value={() => data.caption ?? '', (v) => (data.caption = v)}></textarea></label>
		<label class="area">{ASSETS.description}<textarea rows="3" maxlength="4000" bind:value={() => data.description ?? '', (v) => (data.description = v)}></textarea></label>
		<TextField id="asset-group" label={ASSETS.group} bind:value={() => data.group ?? '', (v) => (data.group = v)} maxlength={100} />
		<Select id="asset-pair" label={ASSETS.pair} placeholder={ASSETS.any} options={[{ value: '', label: '—' }, ...others.map((o) => ({ value: o.id, label: o.label }))]} bind:value={() => data.pair_id ?? '', (v) => (data.pair_id = v)} />
		<TextField id="asset-language" label={ASSETS.language} bind:value={() => data.language ?? '', (v) => (data.language = v)} maxlength={20} />
		<Select id="asset-licence" label={ASSETS.licence} options={licences} bind:value={() => data.licence_kind ?? 'unknown', (v) => (data.licence_kind = v as AssetData['licence_kind'])} />
		<label class="area">{ASSETS.licenceText}<textarea rows="2" maxlength="1000" bind:value={() => data.licence_text ?? '', (v) => (data.licence_text = v)}></textarea></label>
		<TextField id="asset-author" label={ASSETS.author} bind:value={() => data.author ?? '', (v) => (data.author = v)} maxlength={200} />
		<TextField id="asset-attribution" label={ASSETS.attribution} bind:value={() => data.attribution ?? '', (v) => (data.attribution = v)} maxlength={300} />
		<TextField id="asset-source" type="url" label={ASSETS.sourceUrl} bind:value={() => data.source_url ?? '', (v) => (data.source_url = v)} maxlength={2000} dir="ltr" />
		<NumberField id="asset-sort" label={ASSETS.order} bind:value={() => data.sort ?? 0, (v) => (data.sort = v ?? 0)} />
		<NumberField id="asset-fx" label={ASSETS.focalX} min={0} max={100} bind:value={fx} />
		<NumberField id="asset-fy" label={ASSETS.focalY} min={0} max={100} bind:value={fy} />
		<Checkbox id="asset-archived" label={ASSETS.isArchived} bind:checked={() => data.archived ?? false, (v) => (data.archived = v)} />
		{#if mayConsent && consentRead !== null}
			<fieldset data-testid="consent">
				<legend>{ASSETS.consentTitle}</legend>
				<Select id="asset-consent" label={ASSETS.consent} options={consents} bind:value={() => consent, (v) => (consent = v as Consent)} />
				<label class="area">{ASSETS.consentNote}<textarea rows="3" maxlength="2000" bind:value={note}></textarea></label>
				<label class="area">{ASSETS.consentHosts}<textarea rows="2" dir="ltr" bind:value={hosts}></textarea></label>
			</fieldset>
		{/if}
		{#if error}<p class="error" role="alert">{error}</p>{/if}
		<div class="buttons">
			<Button variant="primary" type="submit" loading={busy}>{ASSETS.save}</Button>
			<Button onclick={() => (open = false)}>{ASSETS.close}</Button>
		</div>
	</form>
</Sheet>

<style>
	.form,
	fieldset {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	fieldset {
		margin: 0;
		padding: 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.area {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	textarea {
		inline-size: 100%;
		padding: 0.5rem 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		font: inherit;
		font-weight: 400;
	}
	textarea:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	.hint {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
