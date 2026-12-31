<script lang="ts">
	import { Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';
	import { PATTERNS } from '$lib/messages/patterns';
	import { inputOf, PRESS, type Press } from './press';

	/** The question before a command of a row runs, and what became of it. Mount it anew for each press. */
	interface Props {
		press: Press;
		row: { key: string; version: number | null };
		/** The row's own title: a person's text. */
		name: string;
		/** `changed`: the list is to be read again. */
		onclose: (changed: boolean) => void;
		/** The answer never came: read again before the person presses again. */
		onunknown: () => void;
	}

	let { press, row, name, onclose, onunknown }: Props = $props();
	// svelte-ignore state_referenced_locally
	const words = PRESS[press.command];
	const short = $derived(name.length > 60 ? `${name.slice(0, 60)}…` : name);
	let open = $state(true);
	let busy = $state(false);
	let failure = $state('');
	let unknown = $state(false);

	async function run() {
		if (busy) return;
		busy = true;
		failure = '';
		try {
			const answer = await runCommand<{ refused?: unknown } | null>(press.command, inputOf(press, row));
			// Some commands answer 200 and say «no» inside: that is not done.
			if (answer?.refused) failure = typeof answer.refused === 'string' ? answer.refused : KIT.pressRefused;
			else {
				open = false;
				onclose(true);
			}
		} catch (e) {
			if (e instanceof Problem) failure = problemMessage(e);
			else {
				unknown = true;
				failure = KIT.pressUnknown;
				onunknown();
			}
		} finally {
			busy = false;
		}
	}

	$effect(() => {
		if (!open) onclose(false);
	});
</script>

<Dialog bind:open title="{words.name()}: «{short}»" description={words.after()}>
	{#if failure}<p role="alert">{failure}</p>{/if}
	{#snippet actions()}
		<Button variant="danger" loading={busy} onclick={run}>{unknown ? KIT.pressAgain : words.yes()}</Button>
		<Button variant="quiet" disabled={busy} onclick={() => (open = false)}>{PATTERNS.cancel}</Button>
	{/snippet}
</Dialog>
