<script lang="ts">
	import { EmptyState } from '$lib/components';
	import { HOME } from '$lib/messages/home';
	import OperatorHome from './OperatorHome.svelte';
	import { operator } from './gate';

	/**
	 * The operator home's permanent address (#804). The same gate as the home
	 * address: on the control room, for a holder of `fleet:read`, the screen;
	 * for anyone else a line that it is not here, and none of its reads asked.
	 */
	let who = $state<boolean | null>(null);

	$effect(() => {
		let live = true;
		operator().then((yes) => live && (who = yes));
		return () => {
			live = false;
		};
	});
</script>

{#if who === true}
	<OperatorHome />
{:else if who === false}
	<EmptyState title={HOME.notHere} />
{/if}
