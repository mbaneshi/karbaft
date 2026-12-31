<script module lang="ts">
	import type { Component } from 'svelte';

	/** A view's code, asked for when a document first names it. */
	export type Later = () => Promise<{ default: Component<any> }>;

	/** What has arrived, so that a view drawn a second time stands at once. */
	const arrived = new Map<Later, Component<any>>();

	export async function bring(load: Later): Promise<Component<any>> {
		const { default: view } = await load();
		arrived.set(load, view);
		return view;
	}
</script>

<script lang="ts">
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { NETWORK_ERROR } from '$lib/api';
	import { KIT } from '$lib/messages/kit';

	/** Draws a view once its code is here; until then, the same waiting lines as for its read. */
	let { load, props }: { load: Later; props: Record<string, unknown> } = $props();
	const Here = $derived(arrived.get(load));
</script>

{#if Here}
	<Here {...props} />
{:else}
	{#await bring(load)}
		<div class="view-pending" aria-busy="true" role="status">
			<span class="kit-visually-hidden">{KIT.loading}</span>
			<Skeleton lines={3} />
		</div>
	{:then View}
		<View {...props} />
	{:catch}
		<!-- A second press loads the page anew, and with it the part that did not arrive. -->
		<ErrorPanel message={NETWORK_ERROR} onretry={() => location.reload()} />
	{/await}
{/if}
