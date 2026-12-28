<script lang="ts">
	import DatePicker from '$lib/components/DatePicker.svelte';
	import type { FieldSchema } from '$lib/types';

	/**
	 * A schema day (`x-widget: date`) on the kit's date picker: Jalali in
	 * Persian, Gregorian otherwise. The value stays an ISO `YYYY-MM-DD`
	 * string; empty is `''` (the field is left out). A required day has no
	 * «clear», and while empty it asks for a pick; saving it empty is refused
	 * by the server and the reason stands under the field.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string | null; error?: string; required?: boolean } = $props();
</script>

<DatePicker {id} {label} hint={field['x-hint']} {error} {required} bind:value={() => value || null, (v) => (value = v ?? '')} />
