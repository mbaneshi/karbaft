<script lang="ts" module>
	import { listEntities as list } from '$lib/api/entities';
	import type { Option as Opt } from '$lib/components/types';

	/** The site's pages as link targets: one fetch shared by an editor's link fields, kept 30 s. */
	let cached: Promise<Opt[]> | null = null;
	let at = 0;
	function sitePages(): Promise<Opt[]> {
		if (Date.now() - at > 30_000) cached = null;
		at = cached ? at : Date.now();
		cached ??= list('page', { limit: 100 })
			.then((r) =>
				r.items
					.filter((p) => typeof p.data.slug === 'string' && p.data.slug !== 'home')
					.map((p) => ({ value: `/${p.data.slug}`, label: String(p.data.title || p.data.slug) }))
			)
			.catch(() => {
				cached = null;
				return [];
			});
		return cached;
	}
</script>

<script lang="ts">
	import Select from '$lib/components/Select.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { latinDigits } from '$lib/components/digits';
	import { UI } from '$lib/messages/ui';
	import type { Option } from '$lib/components/types';
	import type { FieldSchema } from '$lib/types';

	/**
	 * Where a button or link goes (`x-widget: link`): one of the site's pages
	 * (by title), or a typed address (web, phone, SMS, e-mail). The value is
	 * the address itself (`/about`, `tel:…`), as the server validates it.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string; required?: boolean } = $props();

	const CUSTOM = '__custom';
	let pages = $state<Option[]>([]);
	let custom = $state(false);

	$effect(() => {
		void sitePages().then((p) => (pages = p));
	});

	const options = $derived<Option[]>([
		{ value: '', label: UI.linkNone },
		{ value: '/', label: UI.homePage },
		...pages,
		{ value: '/blog', label: UI.blogPage },
		{ value: CUSTOM, label: UI.linkCustom }
	]);
	const known = $derived(options.some((o) => o.value !== CUSTOM && o.value === (value ?? '')));
	const choice = $derived(custom || !known ? CUSTOM : (value ?? ''));

	/** A bare phone number (any digit script) becomes a `tel:` link. */
	function tidy() {
		const t = (value ?? '').trim();
		if (/^[+0-9۰-۹٠-٩][0-9۰-۹٠-٩ \-]{3,}$/.test(t)) value = `tel:${latinDigits(t).replace(/[ -]/g, '')}`;
	}

	function pick(v: string) {
		if (v === CUSTOM) {
			custom = true;
			if (known) value = '';
			return;
		}
		custom = false;
		value = v;
	}
</script>

<div class="link">
	<Select {id} {label} {required} {options} value={choice} onchange={pick} error={choice === CUSTOM ? undefined : error} />
	{#if choice === CUSTOM}
		<TextField id="{id}-url" label={UI.linkAddress} hint={UI.linkHint} bind:value {error} maxlength={field.maxLength} dir="ltr" onblur={tidy} />
	{/if}
</div>

<style>
	.link {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}
</style>
