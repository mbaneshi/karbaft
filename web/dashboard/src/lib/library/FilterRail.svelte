<script lang="ts">
	import { CONSENTS, LICENCES, type Consent, type Filters, type Licence } from '$lib/api/assets';
	import { Checkbox, Select, TextField } from '$lib/components';
	import { ASSETS } from '$lib/messages/assets';

	let { query = $bindable(''), filters = $bindable({}) }: { query: string; filters: Filters } = $props();

	const all = { value: '', label: ASSETS.any };
	const licences = [all, ...LICENCES.map((value) => ({ value, label: ASSETS.licences[value] }))];
	const consents = [all, ...CONSENTS.map((value) => ({ value, label: ASSETS.consents[value] }))];
	const set = (patch: Partial<Filters>) => (filters = { ...filters, ...patch });
</script>

<div class="rail">
	<TextField
		id="asset-search"
		type="search"
		label={ASSETS.search}
		bind:value={query}
		onkeydown={(e) => {
			if (e.key === 'Escape') query = '';
		}}
	/>
	<details>
		<summary>{ASSETS.filters}</summary>
		<div class="fields">
			<Select id="f-licence" label={ASSETS.licence} placeholder={ASSETS.any} options={licences} bind:value={() => filters.licence ?? '', (v) => set({ licence: (v || undefined) as Licence | undefined })} />
			<Select id="f-consent" label={ASSETS.consent} placeholder={ASSETS.any} options={consents} bind:value={() => filters.consent_status ?? '', (v) => set({ consent_status: (v || undefined) as Consent | undefined })} />
			<TextField id="f-tag" label={ASSETS.tag} bind:value={() => filters.tag ?? '', (v) => set({ tag: v.trim() || undefined })} />
			<TextField id="f-group" label={ASSETS.group} bind:value={() => filters.group ?? '', (v) => set({ group: v.trim() || undefined })} />
			<Checkbox id="f-needs" label={ASSETS.needsDescription} bind:checked={() => !!filters.needs_description, (v) => set({ needs_description: v || undefined })} />
			<Checkbox id="f-alt" label={ASSETS.noAlt} bind:checked={() => !!filters.no_alt, (v) => set({ no_alt: v || undefined })} />
			<Checkbox id="f-archived" label={ASSETS.archived} bind:checked={() => !!filters.archived, (v) => set({ archived: v || undefined })} />
		</div>
	</details>
</div>

<style>
	.rail {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	summary {
		cursor: pointer;
		min-block-size: var(--size-touch);
		align-content: center;
	}
	.fields {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
		align-items: end;
		gap: var(--space-gap-inline);
	}
</style>
