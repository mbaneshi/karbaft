<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import Field from './Field.svelte';

	let {
		id,
		label,
		value = $bindable(''),
		hint,
		error,
		required = false,
		type = 'text',
		...rest
	}: Omit<HTMLInputAttributes, 'value' | 'required' | 'type'> & {
		id: string;
		label: string;
		value?: string;
		hint?: string;
		error?: string;
		required?: boolean;
		type?: 'text' | 'email' | 'password' | 'search' | 'tel' | 'url';
	} = $props();
</script>

<Field {id} {label} {hint} {error} {required}>
	{#snippet control(c)}
		<input
			{...rest}
			id={c.id}
			class="kit-input"
			{type}
			{required}
			bind:value
			aria-describedby={c.describedby}
			aria-invalid={c.invalid || undefined}
		/>
	{/snippet}
</Field>
