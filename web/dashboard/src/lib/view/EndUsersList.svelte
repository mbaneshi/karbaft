<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import type { Row } from '$lib/api/daftar';
	import { endUsers, eraseEndUser, lastFour, maskedLast4, PERM_ERASE, type SignInState } from '$lib/api/endUsers';
	import { siteInfo } from '$lib/api/site';
	import { typedOperator } from '$lib/operatorName';
	import { Button, Dialog, EmptyState, Field, Link, Ltr, toasts } from '$lib/components';
	import { DataTable, type TableColumn, type TableQuery } from '$lib/components/data';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { END_USERS } from '$lib/messages/end-users';

	/**
	 * The site's own members (#91): masked phones, whole-number or last-4 search, erase on request.
	 *
	 * A whole piece: the heading is the document's (`lib/screens/end-users.json`).
	 */
	let {
		who = me,
		list = endUsers,
		erasure = eraseEndUser,
		info = siteInfo
	}: { who?: typeof me; list?: typeof endUsers; erasure?: typeof eraseEndUser; info?: typeof siteInfo } = $props();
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
	let signIn = $state<SignInState | null>(null);
	let operator = $state(END_USERS.operatorFallback);
	/** Rows a last-4 search found (it shows the count, not the site total). */
	let matched = $state(0);
	let target = $state<Row | null>(null);
	/** The one account an exact-number search found: the erase-on-request path. */
	let found = $state<Row | null>(null);
	let confirming = $state(false);
	let erasing = $state(false);

	$effect(() => {
		who()
			.then((u) => (perms = u.perms))
			.catch(() => (perms = []));
	});

	const canErase = $derived(allowed(perms, PERM_ERASE));
	/** The four digits of a last-4 search, or null for a whole number (or none). */
	const last4 = $derived(phone ? lastFour(phone) : null);
	const ready = $derived(!signIn || (signIn.enabled && signIn.sms));

	$effect(() => {
		if (ready) return;
		info()
			.then((i) => (operator = typedOperator(i.operator_name) || END_USERS.operatorFallback))
			.catch(() => {});
	});

	async function load(q: TableQuery) {
		const r = await list({ after: q.after, limit: q.limit, phone: phone || undefined });
		total = r.total;
		if (r.sign_in) signIn = r.sign_in;
		// Erase on request needs the whole number: four digits never prove who asks.
		found = phone && !last4 && r.rows.length === 1 ? r.rows[0] : null;
		if (!last4) return { rows: r.rows, next: r.next };
		matched = q.after ? matched + r.rows.length : r.rows.length;
		const shown = maskedLast4(last4);
		const rows = r.rows.map((row) => ({
			...row,
			cells: { ...row.cells, phone: { state: 'value' as const, value: shown } }
		}));
		return { rows, next: r.next };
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
			await erasure(target.key);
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

<form class="search" onsubmit={find}>
	<Field id="end-user-phone" label={END_USERS.search} hint={END_USERS.searchHint}>
		{#snippet control(c)}
			<div class="row">
				<input
					id={c.id}
					class="kit-input"
					type="tel"
					inputmode="tel"
					dir="ltr"
					autocomplete="off"
					bind:value={typed}
					aria-describedby={c.describedby}
				/>
				<Button type="submit" variant="primary" icon="search">{END_USERS.find}</Button>
				{#if phone}<Button variant="quiet" onclick={clear}>{END_USERS.clear}</Button>{/if}
			</div>
		{/snippet}
	</Field>
</form>

{#if total !== null && !phone}<p class="total" data-testid="total">{END_USERS.total(total)}</p>{/if}
{#if last4 && matched > 0}<p class="total" data-testid="last4-note">{END_USERS.last4Note(matched)}</p>{/if}

{#key generation}
	<DataTable label={END_USERS.table} {columns} {load} tools={false} onrowopen={canErase ? open : undefined}>
		{#snippet empty()}
			<div data-testid="empty">
				{#if phone}
					<EmptyState title={last4 ? END_USERS.notFoundLast4 : END_USERS.notFound} icon="search" />
				{:else if signIn && !signIn.enabled}
					<EmptyState title={END_USERS.offTitle} text={END_USERS.offText} icon="address-book">
						{#snippet action()}<p class="how" data-testid="how">{END_USERS.howToConnect(operator)}</p>{/snippet}
					</EmptyState>
				{:else if signIn && !signIn.sms}
					<EmptyState title={END_USERS.noSmsTitle} text={END_USERS.noSmsText} icon="address-book">
						{#snippet action()}<p class="how" data-testid="how">{END_USERS.howToConnect(operator)}</p>{/snippet}
					</EmptyState>
				{:else}
					<EmptyState title={END_USERS.empty} text={END_USERS.emptyText} icon="address-book">
						{#snippet action()}<Link href="/u/sign-in" external>{END_USERS.signInLink}</Link>{/snippet}
					</EmptyState>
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
		max-inline-size: 36rem;
	}
	/* Input and buttons on one line at every width; the hint sits below. */
	.row {
		display: flex;
		align-items: stretch;
		gap: var(--space-gap-inline);
	}
	.row input {
		flex: 1 1 auto;
		min-inline-size: 0;
	}
	.row :global(.btn) {
		flex: none;
	}
	.how {
		margin: 0;
		max-inline-size: 32rem;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.found {
		margin: var(--space-gap-stack) 0 0;
	}
	.total {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
</style>
