<script lang="ts">
	import Select from '$lib/components/Select.svelte';
	import { enumOptions } from '$lib/schemaFields';
	import type { FieldSchema } from '$lib/types';

	/** A schema enum on the kit's select, each value shown by its Persian label (`x-labels`). */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: {
		id: string;
		label: string;
		field: FieldSchema;
		value: string | number | null;
		error?: string;
		required?: boolean;
	} = $props();

	const options = $derived(enumOptions(field));
	const pick = (v: string) => {
		const i = (field.enum ?? []).findIndex((e) => String(e) === v);
		value = i === -1 ? v : field.enum![i];
	};
	/** An optional choice with a «none» option (`null` in `enum`) shows it while nothing is chosen. */
	const shown = $derived(value == null ? ((field.enum ?? []).includes(null) ? 'null' : '') : String(value));
</script>

<Select {id} {label} {required} {options} hint={field['x-hint']} value={shown} {error} onchange={pick} />
