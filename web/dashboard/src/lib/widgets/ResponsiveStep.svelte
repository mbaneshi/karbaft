<script lang="ts">
	import Select from '$lib/components/Select.svelte';
	import { enumOptions } from '$lib/schemaFields';
	import { UI } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';

	/**
	 * A style key that may change by screen (UI primitives stage 5b): one
	 * step everywhere, and under «اندازهٔ صفحه‌نمایش» the step from the tablet
	 * and from the desktop screens up. Writes the plain step when only the
	 * first is set, `{base, tablet?, desktop?}` otherwise, nothing when cleared.
	 */
	let {
		idPrefix,
		name,
		schema,
		value,
		write
	}: {
		idPrefix: string;
		name: string;
		/** The key's schema: `anyOf: [<the steps>, {base, tablet, desktop}]`. */
		schema: FieldSchema;
		value: unknown;
		write: (v: unknown) => void;
	} = $props();

	type Steps = { base?: string; tablet?: string; desktop?: string };
	const steps = $derived((schema.anyOf?.[0] ?? {}) as FieldSchema);
	const options = $derived(enumOptions(steps));
	const label = $derived(schema['x-label'] ?? name);

	// svelte-ignore state_referenced_locally
	const start: Steps = typeof value === 'string' ? { base: value } : ((value ?? {}) as Steps);
	let base = $state(start.base ?? '');
	let tablet = $state(start.tablet ?? '');
	let desktop = $state(start.desktop ?? '');

	const none = (v: string) => v === '' || v === 'null';
	function save() {
		if (none(base)) return write(undefined);
		const by = { ...(none(tablet) ? {} : { tablet }), ...(none(desktop) ? {} : { desktop }) };
		write(Object.keys(by).length ? { base, ...by } : base);
	}
	const set = (which: 'base' | 'tablet' | 'desktop') => (v: string) => {
		if (which === 'base') base = v;
		else if (which === 'tablet') tablet = v;
		else desktop = v;
		save();
	};
	const shown = (v: string) => (none(v) ? 'null' : v);
</script>

<fieldset class="responsive" data-style-key={name}>
	<legend>{label}</legend>
	<Select id="{idPrefix}f-{name}" label={UI.everywhere} {options} value={shown(base)} onchange={set('base')} />
	<fieldset class="screens">
		<legend>{UI.byScreen}</legend>
		<Select id="{idPrefix}f-{name}-tablet" label={UI.fromTablet} {options} value={shown(tablet)} disabled={none(base)} onchange={set('tablet')} />
		<Select id="{idPrefix}f-{name}-desktop" label={UI.fromDesktop} {options} value={shown(desktop)} disabled={none(base)} onchange={set('desktop')} />
	</fieldset>
</fieldset>

<style>
	fieldset {
		margin: 0 0 var(--space-gap-inline);
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: 0.35rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.screens {
		padding-inline-start: var(--space-gap-inline);
		border-inline-start: 2px solid var(--color-border-default);
	}
</style>
