<script lang="ts">
	import { LOST } from '$lib/messages/lost';
	import Button from './Button.svelte';

	/**
	 * A part of the program did not arrive: says so, with a way to load the page again (which asks for
	 * it anew). For whatever asks for a part of the program late and does not get it.
	 * Its two texts are the ones in app.html, part of the page itself: the words' file may be the other
	 * thing that did not arrive, and this window must still speak the reader's language. The line about
	 * those words (`#karb-lost-words`) is not shown while this stands.
	 */
	const lang = document.documentElement.lang.slice(0, 2);
	const panel = document.querySelector<HTMLTemplateElement>('#karb-lost-panel')?.content.querySelector(`[data-l='${lang}']`);
	const piece = panel?.querySelector('p')?.textContent ?? LOST.piece;
	const load = panel?.querySelector('button')?.textContent ?? LOST.load;
</script>

<div class="piece-lost" role="alert">
	<p>{piece}</p>
	<Button onclick={() => location.reload()}>{load}</Button>
</div>

<style>
	.piece-lost {
		display: grid;
		gap: var(--space-gap-stack);
		justify-items: center;
		padding: var(--space-inset-card);
		text-align: center;
	}

	:global(body:has(.piece-lost) #karb-lost-words) {
		display: none !important;
	}
</style>
