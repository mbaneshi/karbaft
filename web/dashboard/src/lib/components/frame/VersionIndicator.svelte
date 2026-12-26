<script lang="ts">
	import { version, type VersionInfo } from '$lib/api/site';
	import { faDigits } from '../digits';
	import { KIT } from '$lib/messages/kit';

	/** The running version (S4). "Update available" waits for the control room (box 2). */
	let info = $state<VersionInfo | null>(null);
	let failed = $state(false);
	/** «0.18.26»: what a person can read out on the phone. The exact build is in the title. */
	const release = (v: string) => /^v?\d+\.\d+\.\d+/.exec(v)?.[0] ?? v;

	$effect(() => {
		version().then(
			(v) => (info = v),
			() => (failed = true)
		);
	});
</script>

<span class="version" title={info ? `${info.version} · build ${info.build}` : undefined}>
	{#if info}
		{KIT.version} <bdi dir="ltr">{faDigits(release(info.version))}</bdi>
	{:else if failed}
		{KIT.versionUnknown}
	{/if}
</span>

<style>
	.version {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
