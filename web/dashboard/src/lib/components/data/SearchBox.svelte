<script lang="ts">
	import TextField from '../TextField.svelte';

	/**
	 * The search field of a list: what is typed applies after a short pause, or
	 * at once on Enter. It stays in the caller's state, never in the address.
	 */
	let {
		id,
		label,
		text,
		hint,
		typed = $bindable(''),
		q = $bindable('')
	}: {
		id: string;
		/** Names the search region: «search in <the list>». */
		label: string;
		/** The field's own label. */
		text: string;
		/** What is searched. */
		hint?: string;
		typed?: string;
		/** The applied search. */
		q?: string;
	} = $props();

	let timer: ReturnType<typeof setTimeout> | undefined;
	function oninput() {
		clearTimeout(timer);
		timer = setTimeout(() => (q = typed.trim()), 300);
	}
	function onsubmit(e: SubmitEvent) {
		e.preventDefault();
		clearTimeout(timer);
		q = typed.trim();
	}
</script>

<form class="search" role="search" aria-label={label} {onsubmit}>
	<TextField {id} type="search" label={text} {hint} bind:value={typed} {oninput} />
</form>

<style>
	.search {
		max-inline-size: 24rem;
	}
</style>
