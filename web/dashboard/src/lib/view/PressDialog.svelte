<script lang="ts">
	import { isRefusal } from '$lib/api/core';
	import { runCommand } from '$lib/api/commands';
	import type { Row } from '$lib/api/daftar';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import { toasts } from '$lib/components/toast.svelte';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';
	import { PATTERNS } from '$lib/messages/patterns';
	import { inputOf, PRESS, type Press } from './press';

	/** The question before a command of a row runs, and what became of it. Mount it anew for each press. */
	interface Props {
		press: Press;
		row: { key: string; version: number | null; cells: Row['cells'] };
		/** The row's own title: a person's text. */
		name: string;
		/** `changed`: the list is to be read again. */
		onclose: (changed: boolean) => void;
		/** It is not known whether it was done: the list's rows read anew, or null when that failed too. */
		onunknown: () => Promise<{ key: string; version: number | null }[] | null>;
	}

	let { press, row, name, onclose, onunknown }: Props = $props();
	// svelte-ignore state_referenced_locally
	const words = PRESS[press.command];
	const short = $derived(words.about?.(row.cells) ?? (name.length > 60 ? `${name.slice(0, 60)}…` : name));
	let open = $state(true);
	let busy = $state(false);
	let failure = $state('');
	let unknown = $state(false);
	/** Not known, and the list could not be read either: nothing left but to close. */
	let lost = $state(false);
	// svelte-ignore state_referenced_locally
	let version = row.version;

	async function run() {
		if (busy) return;
		busy = true;
		failure = '';
		try {
			const answer = await runCommand<{ refused?: unknown } | null>(press.command, inputOf(press, { key: row.key, version }));
			// Some commands answer 200 and say «no» inside: that is not done.
			if (answer?.refused) failure = typeof answer.refused === 'string' ? answer.refused : KIT.pressRefused;
			else {
				toasts.show(KIT.pressDone, 'success');
				open = false;
				onclose(true);
			}
		} catch (e) {
			if (isRefusal(e)) {
				failure = problemMessage(e);
				// Gone, or changed elsewhere: the list is old. No second press from this window.
				if ([404, 409, 412].includes(e.status)) {
					await onunknown();
					lost = true;
				}
			}
			else {
				unknown = true;
				failure = KIT.pressUnknown;
				// «Again» waits for this: busy until the list is read.
				const rows = await onunknown();
				const now = rows?.find((r) => r.key === row.key);
				if (!rows) lost = true;
				else if (now) version = now.version;
				else if (open) {
					toasts.show(KIT.pressDone, 'success');
					open = false;
				}
			}
		} finally {
			busy = false;
		}
	}

	$effect(() => {
		if (!open) onclose(false);
	});
</script>

<!-- It stays while busy: closed by Escape, a second press from the row would send a second command. -->
<Dialog bind:open={() => open, (v) => (open = v || busy)} title="{words.name()}: «{short}»" description={words.after()}>
	{#if failure}<p role="alert">{failure}</p>{/if}
	{#snippet actions()}
		{#if !lost}<Button variant="danger" loading={busy} onclick={run}>{unknown ? KIT.pressAgain : words.yes()}</Button>{/if}
		<Button variant="quiet" disabled={busy} onclick={() => (open = false)}>{unknown || lost ? KIT.pressClose : PATTERNS.cancel}</Button>
	{/snippet}
</Dialog>
