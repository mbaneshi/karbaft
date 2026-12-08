<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import type { Row } from '$lib/api/daftar';
	import { endUsers, eraseEndUser, PERM_ERASE } from '$lib/api/endUsers';
	import { Button, Dialog, EmptyState, Ltr, PageHeader, TextField, toasts } from '$lib/components';
	import { DataTable, type TableColumn, type TableQuery } from '$lib/components/data';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { END_USERS } from '$lib/messages/end-users';

	/** The site's own members (#91): masked phones, exact-number search, erase on request. */
	const columns: TableColumn[] = [
		{ key: 'id', label: END_USERS.columns.id, kind: 'text', mask: 'visible' },
		{ key: 'phone', label: END_USERS.columns.phone, kind: 'text', mask: 'masked' },
		{ key: 'created_at', label: END_USERS.columns.created_at, kind: 'datetime', mask: 'visible' },
		{ key: 'last_seen_at', label: END_USERS.columns.last_seen_at, kind: 'datetime', mask: 'visible' },
		{ key: 'sessions', label: END_USERS.columns.sessions, kind: 'integer', mask: 'visible' }
	];

	let total = $state<number | null>(null);
	let typed = $state('');
	let phone = $state('');
	let generation = $state(0);
	let perms = $state<string[]>([]);
	let target = $state<Row | null>(null);
	/** The one account an exact-number search found: the erase-on-request path. */
	let found = $state<Row | null>(null);
	let confirming = $state(false);
	let erasing = $state(false);

	$effect(() => {
		me()
			.then((u) => (perms = u.perms))
			.catch(() => (perms = []));
	});

	const canErase = $derived(allowed(perms, PERM_ERASE));

	async function load(q: TableQuery) {
		const r = await endUsers({ after: q.after, limit: q.limit, phone: phone || undefined });
		total = r.total;
		found = phone && r.rows.length === 1 ? r.rows[0] : null;
		return { rows: r.rows, next: r.next };
	}

	function find(e: SubmitEvent) {
		e.preventDefault();
		phone = typed.trim();
		generation++;
	}

	function erasePrompt() {
		if (found) open(found);
	}

	function clear() {
		typed = '';
		phone = '';
		generation++;
	}

	function open(row: Row) {
		if (!canErase) return;
		target = row;
		confirming = true;
	}

	async function erase() {
		if (!target) return;
		erasing = true;
		try {
			await eraseEndUser(target.key);
			toasts.show(END_USERS.erased, 'success');
			confirming = false;
			target = null;
			generation++;
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger', 0);
		} finally {
			erasing = false;
		}
	}
</script>

<PageHeader title={END_USERS.title} description={END_USERS.intro} />

<form class="search" onsubmit={find}>
	<TextField id="end-user-phone" type="tel" label={END_USERS.search} hint={END_USERS.searchHint} bind:value={typed} dir="ltr" inputmode="tel" />
	<Button type="submit" variant="primary" icon="search">{END_USERS.find}</Button>
	{#if phone}<Button variant="quiet" onclick={clear}>{END_USERS.clear}</Button>{/if}
</form>

{#if total !== null && !phone}<p class="total" data-testid="total">{END_USERS.total(total)}</p>{/if}

{#key generation}
	<DataTable label={END_USERS.table} {columns} {load} tools={false} onrowopen={canErase ? open : undefined}>
		{#snippet empty()}
			<div data-testid="empty">
				{#if phone}
					<EmptyState title={END_USERS.notFound} icon="search" />
				{:else}
					<EmptyState title={END_USERS.empty} text={END_USERS.emptyText} icon="address-book" />
				{/if}
			</div>
		{/snippet}
	</DataTable>
{/key}

{#if found && canErase}
	<p class="found"><Button variant="danger" onclick={erasePrompt}>{END_USERS.erase}</Button></p>
{/if}

<Dialog bind:open={confirming} title={END_USERS.eraseTitle} description={END_USERS.eraseText}>
	{#if target}<p><Ltr code text={target.key} /></p>{/if}
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (confirming = false)}>{END_USERS.cancel}</Button>
		<Button variant="danger" loading={erasing} onclick={erase}>{END_USERS.eraseConfirm}</Button>
	{/snippet}
</Dialog>

<style>
	.search {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
	}
	.found {
		margin: var(--space-gap-stack) 0 0;
	}
	.total {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
</style>
