<script lang="ts">
	import { version, type VersionInfo } from '$lib/api/site';
	import { faDigits } from '../digits';
	import { KIT } from '$lib/messages/kit';

	/** The running version (S4). "Update available" waits for the control room (box 2). */
	let info = $state<VersionInfo | null>(null);
	let failed = $state(false);

	$effect(() => {
		version().then(
			(v) => (info = v),
			() => (failed = true)
		);
	});
</script>

<span class="version" title={info ? `build ${info.build}` : undefined}>
	{#if info}
		{KIT.version} <bdi dir="ltr">{faDigits(info.version)}</bdi>
	{:else if failed}
		{KIT.versionUnknown}
	{/if}
</span>

<style>
	.version {
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
	}
</style>
