<script lang="ts">
	import { apiNames, createApiKey, createMcpKey, mcpTypes, type ApiName, type McpType } from '$lib/api/mcp';
	import { ErrorPanel, Skeleton } from '$lib/components';
	import NewKey from '../../routes/mcp/NewKey.svelte';
	import { message } from '../../routes/mcp/refusal';
	import { isOff, useScreen } from './screenState.svelte';

	/**
	 * A whole piece, the form of a new access key moved here: it reads what a
	 * key could reach, makes it, shows it once, and has the list beside it read
	 * again.
	 */
	let {
		typesOf = mcpTypes,
		namesOf = apiNames,
		make = createMcpKey,
		makeForProgram = createApiKey
	}: { typesOf?: typeof mcpTypes; namesOf?: typeof apiNames; make?: typeof createMcpKey; makeForProgram?: typeof createApiKey } = $props();

	const screen = useScreen();
	const LIST = JSON.stringify({ from: 'mcp.keys' });
	let known = $state<{ types: McpType[]; names: ApiName[] } | null>(null);
	let failure = $state('');
	let off = $state(false);

	async function load() {
		failure = '';
		try {
			const types = (await typesOf()).items;
			// Without this list the form still works for assistants.
			const names = await namesOf()
				.then((n) => n?.items ?? [])
				.catch(() => []);
			known = { types, names };
		} catch (e) {
			// With the module off the table says so: nothing to fill in here.
			if (isOff(e)) off = true;
			else failure = message(e);
		}
	}
	void load();
</script>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void load()} />
{:else if known}
	<NewKey {...known} {make} {makeForProgram} onmade={() => void screen.again.set(LIST, (screen.again.get(LIST) ?? 0) + 1)} />
{:else if !off}
	<Skeleton lines={4} />
{/if}
