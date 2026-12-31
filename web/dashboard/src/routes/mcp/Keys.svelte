<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { apiNames, mcpKeys, mcpTypes, revokeMcpKey, type ApiName, type McpKey, type McpType, type NewMcpKey } from '$lib/api/mcp';
	import { Badge, Button, EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { MCP } from './messages';
	import { message } from './refusal';
	import NewKey from './NewKey.svelte';

	/**
	 * Access keys for outside assistants (the MCP door, #459): make one,
	 * see the active ones, revoke one. A new key is shown once, here, and
	 * is kept only in this page's memory until it is dismissed.
	 */
	let keys = $state<McpKey[]>([]);
	let types = $state<McpType[]>([]);
	let loaded = $state(false);
	let loadError = $state('');
	/** The module is not on for this site: a state, with nothing to retry. */
	let off = $state(false);
	let error = $state('');
	let notice = $state('');

	/** The key just made: forgotten when it is revoked. */
	let fresh = $state<NewMcpKey | null>(null);
	let names = $state<ApiName[]>([]);

	let asking = $state<string | null>(null);
	let revoking = $state<string | null>(null);

	const nameLabel = $derived(new Map(names.map((n) => [n.name, n.label])));
	const typeLabel = $derived(new Map(types.map((t) => [t.type, t.label])));

	async function load() {
		loadError = '';
		try {
			const [k, t] = await Promise.all([mcpKeys(), mcpTypes()]);
			keys = k.keys;
			types = t.items;
			loaded = true;
			// Without this list the screen still works for assistants.
			names = await apiNames()
				.then((n) => n?.items ?? [])
				.catch(() => []);
		} catch (e) {
			off = e instanceof Problem && e.code === 'module.disabled';
			loadError = off ? '' : message(e);
		}
	}

	$effect(() => {
		load();
	});

	async function revoke(id: string) {
		revoking = id;
		error = '';
		notice = '';
		try {
			await revokeMcpKey(id);
			keys = keys.filter((k) => k.id !== id);
			if (fresh?.id === id) fresh = null;
			notice = MCP.revoked;
		} catch (err) {
			error = message(err);
		} finally {
			revoking = null;
			asking = null;
		}
	}

	/** An assistant's key reads; a program's only where one of its calls does. */
	const reads = (k: McpKey) => !k.api?.length || k.api.some((n) => n.endsWith('.read') || n.endsWith('.find'));

</script>

<PageHeader noGuide={off} title={MCP.title} description={MCP.intro} />

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p class="notice" role="status">{notice}</p>{/if}

{#if off}
	<EmptyState title={MCP.off} icon="power" />
{:else if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else}
	<NewKey {types} {names} bind:fresh onmade={async () => void (keys = (await mcpKeys()).keys)} />

	<section aria-labelledby="mcp-list">
		<h2 id="mcp-list">{MCP.listTitle}</h2>
		{#if keys.length === 0}
			<div data-testid="empty"><EmptyState title={MCP.empty} text={MCP.emptyText} /></div>
		{:else}
			<ul class="keys">
				{#each keys as k (k.id)}
					<li class="card" aria-labelledby="mcp-key-{k.id}">
						<div class="head" id="mcp-key-{k.id}">{k.label}</div>
						<dl>
							<div><dt>{MCP.created}</dt><dd>{jalali(k.created_at)}</dd></div>
							<div><dt>{MCP.expires}</dt><dd>{jalali(k.expires_at)}</dd></div>
							<div><dt>{MCP.lastUsed}</dt><dd>{k.last_used_at ? jalali(k.last_used_at) : MCP.never}</dd></div>
							<div>
								<dt>{MCP.scope}</dt>
								<dd class="badges">
									{#if k.api?.length}
										<Badge tone="warning">{MCP.kind}</Badge>
										{#each k.api as n (n)}<Badge>{nameLabel.get(n) ?? n}</Badge>{/each}
									{:else if k.types?.length}
										{#each k.types as t (t)}<Badge>{typeLabel.get(t) ?? t}</Badge>{/each}
									{:else}
										<Badge tone="info">{MCP.all}</Badge>
									{/if}
									{#if k.unpublished}<Badge tone="info">{MCP.seesUnpublished}</Badge>{:else if reads(k)}<Badge>{MCP.publishedOnly}</Badge>{/if}
								</dd>
							</div>
						</dl>
						{#if asking === k.id}
							<div class="ask">
								<span>{MCP.revokeSure}</span>
								<Button variant="danger" loading={revoking === k.id} onclick={() => revoke(k.id)}>{MCP.revokeYes}</Button>
								<Button variant="quiet" disabled={revoking === k.id} onclick={() => (asking = null)}>{MCP.cancel}</Button>
							</div>
						{:else}
							<Button variant="quiet" icon="trash" disabled={revoking !== null} onclick={() => (asking = k.id)}>{MCP.revoke}</Button>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	section {
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-lg);
	}
	.card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.keys {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.head {
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
		font-size: var(--font-size-sm);
		inline-size: 100%;
	}
	dl div {
		display: contents;
	}
	dt {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.ask {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		color: var(--color-state-success);
	}
</style>
