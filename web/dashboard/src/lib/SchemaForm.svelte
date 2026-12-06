<script lang="ts">
	import { fieldMessage } from './messages';
	import type { Errors, FieldSchema, ObjectSchema } from './types';
	import Text from './widgets/Text.svelte';
	import Number from './widgets/Number.svelte';
	import Boolean from './widgets/Boolean.svelte';
	import Select from './widgets/Select.svelte';

	let {
		schema,
		value = $bindable(),
		errors = {},
		errorCodes = {},
		busy = false,
		onsubmit
	}: {
		schema: ObjectSchema;
		value: Record<string, unknown>;
		errors?: Errors;
		/** JSON pointer to the failing schema keyword; shown as Persian text, preferred over `errors`. */
		errorCodes?: Errors;
		busy?: boolean;
		onsubmit?: (value: Record<string, unknown>) => void;
	} = $props();

	const fields = $derived(Object.entries(schema.properties ?? {}));

	/** Widget from `x-widget`; otherwise inferred from the JSON type. Unknown falls back to text. */
	function widgetFor(field: FieldSchema): 'text' | 'number' | 'boolean' | 'select' {
		const w = field['x-widget'];
		if (w === 'text' || w === 'number' || w === 'boolean' || w === 'select') return w;
		if (w === undefined) {
			if (field.enum) return 'select';
			if (field.type === 'boolean') return 'boolean';
			if (field.type === 'number' || field.type === 'integer') return 'number';
		}
		return 'text';
	}

	function submit(e: SubmitEvent) {
		e.preventDefault();
		onsubmit?.($state.snapshot(value));
	}
</script>

<form onsubmit={submit}>
	{#each fields as [name, field] (name)}
		{@const id = `f-${name}`}
		{@const label = field['x-label'] ?? name}
		{@const code = errorCodes[`/${name}`]}
		{@const error = code ? fieldMessage(code, field.minLength) : errors[`/${name}`]}
		{@const widget = widgetFor(field)}
		{#if widget === 'number'}
			<Number {id} {label} {field} {error} bind:value={value[name] as number} />
		{:else if widget === 'boolean'}
			<Boolean {id} {label} {error} bind:value={value[name] as boolean} />
		{:else if widget === 'select'}
			<Select {id} {label} {field} {error} bind:value={value[name] as string} />
		{:else}
			<Text {id} {label} {field} {error} bind:value={value[name] as string} />
		{/if}
	{/each}
	<button type="submit" disabled={busy}>ذخیره</button>
</form>
