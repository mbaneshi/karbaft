<script lang="ts">
	import { setContext } from 'svelte';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { siteAction } from '$lib/api/fleet';
	import { Button, Dialog, Link, PageHeader, toasts } from '$lib/components';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { REQUESTS } from '$lib/messages/fleet';
	import { HOME } from '$lib/messages/home';
	import { fill, draws, SCREENS } from '$lib/screens';
	import { reloadedFor } from '$lib/view/refused';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import { apiReads } from '$lib/view/apiReads';
	import { ROW_ACTIONS, type RowActions } from '$lib/view/rowActions';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import NewRequests from '../fleet/NewRequests.svelte';

	/**
	 * The operator home (#804, step 1): the frame only. The content is the
	 * screen document `operator-home`, drawn by `ViewTree`; each block reads
	 * for itself through `apiReads` and draws its own waiting and failed
	 * state, so one read that fails never blanks the other three. Whoever
	 * mounts this has passed the gate (`./gate`): nothing here asks who the
	 * person is. «تازه‌سازی» draws the tree anew, so each read is asked again.
	 *
	 * A request that waits can be accepted from its row (#852), after a
	 * question, by a person who holds `fleet:accept`.
	 */
	// This screen has no hand-written page: a document that is refused is said so, never half drawn.
	const refused = !draws(SCREENS['operator-home']);
	if (!refused) reloadedFor('operator-home').clear();
	const root = refused ? undefined : fill(SCREENS['operator-home']);
	let attempt = $state(0);

	let mayAccept = $state(false);
	let requested = $state<{ id: string; site: string }[]>([]);
	let asking = $state<{ id: string; site: string } | null>(null);
	let open = $state(false);
	let sending = $state(false);

	$effect(() => {
		me()
			.then((u) => (mayAccept = allowed(u.perms, 'fleet:accept')))
			.catch(() => (mayAccept = false));
	});

	setContext<RowActions>(ROW_ACTIONS, (key) => {
		const r = mayAccept ? requested.find((x) => x.id === key) : undefined;
		return r && { label: REQUESTS.accept, name: HOME.acceptNamed(r.site), run: () => ((asking = r), (open = true)) };
	});

	async function accept() {
		if (!asking || sending) return;
		sending = true;
		try {
			await siteAction('accept', asking.id);
			toasts.show(REQUESTS.accepted, 'success');
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger');
		} finally {
			sending = false;
			open = false;
			// Read again either way: the row has moved on, or someone else moved it.
			attempt++;
		}
	}
</script>

<PageHeader title={HOME.title} description={HOME.intro}>
	{#snippet actions()}
		<span class="site-status"><Link href="{base}/overview">{HOME.siteStatus}</Link></span>
		<Button onclick={() => attempt++}>{HOME.refresh}</Button>
	{/snippet}
</PageHeader>

{#if root}
	{#key attempt}
		<NewRequests demo />
		<svelte:boundary>
			<ViewTree {root} reads={apiReads({ onRequested: (r) => (requested = r) })} />
			{#snippet failed()}<ScreenRefused screen="operator-home" />{/snippet}
		</svelte:boundary>
	{/key}
{:else}
	<ScreenRefused screen="operator-home" />
{/if}

<Dialog bind:open title={HOME.acceptTitle} description={asking ? HOME.acceptText(asking.site) : ''}>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{HOME.cancel}</Button>
		<Button variant="primary" loading={sending} onclick={accept}>{HOME.acceptConfirm}</Button>
	{/snippet}
</Dialog>

<style>
	/* A control beside a button, not a word in a sentence: as tall as the button. */
	.site-status :global(a) {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
</style>
