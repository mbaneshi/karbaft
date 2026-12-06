<script lang="ts">
	let {
		id,
		label,
		value = $bindable(false),
		error
	}: { id: string; label: string; value: boolean; error?: string } = $props();
</script>

<div class="field check">
	<input {id} type="checkbox" bind:checked={value} aria-invalid={error ? 'true' : undefined} />
	<label for={id}>{label}</label>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
