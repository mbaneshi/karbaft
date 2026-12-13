<script lang="ts">
	import { base } from '$app/paths';
	import Link from '$lib/components/Link.svelte';
	import { SETTINGS } from '$lib/messages/settings';

	const T = SETTINGS.official;

	/**
	 * Polish note 37 (quick fix): a site without its own Bale bot cannot
	 * link a chat for notifications from here, so no code is offered;
	 * alerts are to come through the official bot, in the chat the owner
	 * linked on the account page. That is not live yet: until then the
	 * settings form below (SMS mobile only) carries owner alerts.
	 */
</script>

<section class="official" aria-labelledby="official-title" data-official-bot>
	<h2 id="official-title">{T.title}</h2>
	<p>{T.body}</p>
	<p class="note">{T.soon}</p>
	<p><Link href="{base}/account">{T.toAccount}</Link></p>
</section>

<style>
	.official {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		max-inline-size: 40rem;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-inline-start: 4px solid var(--color-state-info);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-md);
	}
	p {
		margin: 0;
	}
	.note {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
