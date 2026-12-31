<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { Asked } from '$lib/api/core';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { jalaliDay } from '$lib/jalali';
	import { DOOR } from './messages';
	import { press, type Call, type Shown } from './press';

	/**
	 * The window in front of a command that reaches outside, pays or erases. It shows what
	 * the server says would happen and sends back the `confirm` of exactly that.
	 */
	let {
		open = $bindable(false),
		title,
		yes,
		no,
		blocked = false,
		page,
		problem = '',
		extra,
		first,
		failed,
		done
	}: {
		open?: boolean;
		title: string;
		yes: string;
		no: string;
		/** The page's own reason the yes cannot be pressed yet. */
		blocked?: boolean;
		/** What the page shows while the door has not been asked yet; null while it reads. */
		page?: Shown | null;
		/** Why the page could not read it. */
		problem?: string;
		/** The page's own lines under what the door shows. */
		extra?: Snippet;
		/** A step of the page's own before the door is asked: its yes, then the command's. */
		first?: () => Promise<Call | null>;
		/** The page's words for an error; it may bring the window up to date too. */
		failed: (e: unknown) => string;
		done: () => void | Promise<void>;
	} = $props();

	let call: Call | null = null;
	let asked = $state<Asked | null>(null);
	let reading = $state(false);
	let changed = $state(false);
	let busy = $state(false);
	let error = $state('');
	// Each opening has its own number: an answer to an earlier one is dropped.
	let turn = 0;

	export function reset() {
		turn++;
		call = null;
		asked = null;
		reading = busy = changed = false;
		error = '';
	}

	/** Ask the door about a command: nothing runs, the answer is shown. */
	export async function ask(next: Call) {
		const mine = turn;
		call = next;
		reading = true;
		try {
			const answer = await press(next);
			if (mine !== turn) return;
			asked = answer;
			if (!answer) await done();
		} catch (e) {
			if (mine === turn) error = failed(e);
		}
		if (mine === turn) reading = false;
	}

	/** One tap, one send: `busy` is set before anything is awaited. */
	async function confirm() {
		if (busy || reading || blocked) return;
		busy = true;
		error = '';
		const mine = turn;
		try {
			if (call && asked) {
				const again = await press(call, asked.confirm);
				if (mine !== turn) return;
				changed = again !== null;
				if (again) asked = again;
				else {
					open = false;
					await done();
				}
			} else {
				const next = await first?.();
				if (mine !== turn) return;
				if (next) await ask(next);
				else {
					open = false;
					await done();
				}
			}
		} catch (e) {
			if (mine === turn) error = failed(e);
		}
		if (mine === turn) busy = false;
	}

	// The yes spins while the door is asked, and a disabled button drops the keyboard's place.
	// It lands on the question, to be read, and never on the yes: Enter alone answers nothing.
	let said = $state<HTMLElement>();
	$effect(() => {
		if (asked) said?.focus();
	});

	const text = (v: unknown) => (typeof v === 'string' ? v : '');
	/** The door's answer, in the window's shape. */
	function answered({ preview }: Asked): Shown {
		const after = preview.after ?? {};
		// An earlier try, or the send that is already there.
		const day = text(preview.before?.sent_at).slice(0, 10);
		return { to: [{ handle: text(after.handle) }], when: DOOR.now, earlier: day && jalaliDay(day), text: text(after.text), note: text(after.note) };
	}
	const shown = $derived(asked ? answered(asked) : page);
</script>

<Dialog bind:open {title}>
	<!-- What the door says arrives after the window is open: it is read out. -->
	<div class="said" aria-live="polite" tabindex="-1" bind:this={said}>
		{#if changed}<p role="alert"><strong>{DOOR.changed}</strong></p>{/if}
		{#if reading}
			<div role="status" aria-label={DOOR.reading}><Skeleton lines={4} /></div>
		{:else if shown}
			<div class="door" data-testid={asked ? 'door-preview' : 'publish-preview'}>
				<p><strong>{DOOR.to}</strong></p>
				<ul>
					{#each shown.to as to, i (i)}
						<li>{to.name} {#if to.handle}<bdi dir="ltr">{to.handle}</bdi>{/if}</li>
					{/each}
				</ul>
				{#if shown.first}<p>{shown.first}</p>{/if}
				{#if shown.when}<p><strong>{DOOR.when}</strong> {shown.when}</p>{/if}
				{#if shown.earlier}<p><strong>{DOOR.earlier}</strong> {shown.earlier}</p>{/if}
				<p><strong>{DOOR.text}</strong></p>
				<p class="whole" dir="auto">{shown.text}</p>
				{#if shown.note}<p class="note">{shown.note}</p>{/if}
				{@render extra?.()}
			</div>
		{:else if !problem}
			<Skeleton lines={4} />
		{/if}
		{#if problem}<p role="alert">{problem}</p>{/if}
	</div>
	{#if error}<p role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{no}</Button>
		<Button variant="primary" loading={busy} disabled={reading || blocked || (!asked && !first)} onclick={(e) => e.detail > 1 || void confirm()}>{yes}</Button>
	{/snippet}
</Dialog>

<style>
	p,
	ul {
		margin: 0;
	}
	.door {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.said:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 6px;
		border-radius: var(--radius-control);
	}
	.note {
		color: var(--color-text-muted);
	}
	.whole {
		white-space: pre-line;
		overflow-wrap: anywhere;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
</style>
