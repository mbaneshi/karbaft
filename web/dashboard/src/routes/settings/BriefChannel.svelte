<script lang="ts">
	import { base } from '$app/paths';
	import Link from '$lib/components/Link.svelte';
	import { SETTINGS } from '$lib/messages/settings';

	const T = SETTINGS.briefChannel;

	let { channel }: { channel: 'bale' | 'sms' | 'none' } = $props();
</script>

<p class="channel" data-brief-channel={channel}>
	{T[channel]}
	<Link href="{base}/settings/notify">{T.toNotify}</Link>
</p>

<style>
	.channel {
		margin-block: 0 var(--space-gap-section);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
