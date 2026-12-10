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
		error
	}: {
		id: string;
		label: string;
		field: FieldSchema;
		value: string | number;
		error?: string;
	} = $props();

	const options = $derived(enumOptions(field));
	const pick = (v: string) => (value = (field.enum ?? []).find((e) => String(e) === v) ?? v);
</script>

<Select {id} {label} {options} hint={field['x-hint']} value={value == null ? '' : String(value)} {error} onchange={pick} />
