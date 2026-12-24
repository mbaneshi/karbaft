<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { apiNames, createApiKey, createMcpKey, mcpKeys, mcpTypes, revokeMcpKey, type ApiName, type McpKey, type McpType, type NewMcpKey } from '$lib/api/mcp';
	import { Badge, Button, Checkbox, EmptyState, ErrorPanel, Ltr, PageHeader, Skeleton, TextField } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { MCP, MCP_ERRORS } from '$lib/messages/mcp';
	import { problemMessage } from '$lib/messages';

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

	let label = $state('');
	let limited = $state(false);
	let unpublished = $state(false);
	let chosen = $state<Record<string, boolean>>({});
	let creating = $state(false);
	let program = $state(false);
	let names = $state<ApiName[]>([]);
	let allowed = $state<Record<string, boolean>>({});
	let freshForProgram = $state(false);
	let fresh = $state<NewMcpKey | null>(null);
	let copyNote = $state('');

	let asking = $state<string | null>(null);
	let revoking = $state<string | null>(null);

	const address = $derived(`${location.origin}${freshForProgram ? '/v1/api/openapi.json' : '/v1/mcp'}`);
	const shown = $derived(names.filter((n) => unpublished || !n.unpublished_only));
	const granting = $derived(shown.filter((n) => allowed[n.name]));
	const nameLabel = $derived(new Map(names.map((n) => [n.name, n.label])));
	const picked = $derived(types.filter((t) => chosen[t.type]).map((t) => t.type));
	const typeLabel = $derived(new Map(types.map((t) => [t.type, t.label])));

	function message(e: unknown): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		if (e.code === 'module.disabled') return MCP.off;
		for (const code of Object.values(e.error_codes ?? {})) {
			if (MCP_ERRORS[code]) return MCP_ERRORS[code];
		}
		return problemMessage(e);
	}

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

	async function create(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		notice = '';
		if (program && granting.length === 0) {
			error = MCP.mayPick;
			return;
		}
		if (!program && limited && picked.length === 0) {
			error = MCP.scopeNone;
			return;
		}
		creating = true;
		try {
			const forProgram = program;
			fresh = forProgram
				? await createApiKey(label.trim(), granting.map((n) => n.name), unpublished)
				: await createMcpKey(label.trim(), limited ? picked : undefined, unpublished);
			freshForProgram = forProgram;
			copyNote = '';
			label = '';
			limited = false;
			unpublished = false;
			chosen = {};
			program = false;
			allowed = {};
			keys = (await mcpKeys()).keys;
		} catch (err) {
			error = message(err);
		} finally {
			creating = false;
		}
	}

	async function copy(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			copyNote = MCP.copied;
		} catch {
			copyNote = MCP.copyFailed;
		}
	}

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

	function can(t: McpType): string {
		return [t.read && MCP.can.read, t.propose && MCP.can.propose].filter(Boolean).join('، ');
	}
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
	{#if fresh}
		<section class="card fresh" aria-labelledby="mcp-fresh" data-testid="fresh">
			<h2 id="mcp-fresh">{MCP.createdTitle}</h2>
			<p class="warn">{MCP.createdOnce}</p>
			<dl>
				<div>
					<dt>{MCP.key}</dt>
					<dd>
						<span class="secret" data-testid="fresh-key"><Ltr code text={fresh.key} /></span>
						<Button variant="quiet" icon="copy" onclick={() => fresh && copy(fresh.key)}>{MCP.copy}</Button>
					</dd>
				</div>
				<div>
					<dt>{MCP.address}</dt>
					<dd>
						<span class="secret"><Ltr code text={address} /></span>
						<Button variant="quiet" icon="copy" onclick={() => copy(address)}>{MCP.copy}</Button>
					</dd>
				</div>
			</dl>
			{#if copyNote}<p class="muted" role="status">{copyNote}</p>{/if}
			<p class="muted">{freshForProgram ? MCP.apiHowTo : MCP.howTo}</p>
			<Button variant="primary" onclick={() => (fresh = null)}>{MCP.done}</Button>
		</section>
	{/if}

	<section class="card" aria-labelledby="mcp-new">
		<h2 id="mcp-new">{MCP.newTitle}</h2>
		<form onsubmit={create}>
			<TextField id="mcp-label" label={MCP.label} hint={MCP.labelHint} bind:value={label} required maxlength={60} />
			{#if names.length}
				<Checkbox id="mcp-program" label={MCP.forProgram} hint={MCP.forProgramHint} bind:checked={program} />
			{/if}
			{#if program}
				<fieldset>
					<legend>{MCP.mayTitle}</legend>
					<p class="muted">{MCP.mayPick}</p>
					<div class="types">
						{#each shown as n (n.name)}
							<Checkbox
								id="mcp-api-{n.name}"
								label={n.label}
								hint={n.waits ? MCP.waits : undefined}
								checked={allowed[n.name] === true}
								onchange={(on) => (allowed = { ...allowed, [n.name]: on })}
							/>
						{/each}
					</div>
					{#if granting.length}
						<div data-testid="may">
							<p class="muted">{MCP.may}</p>
							<ul>
								{#each granting as n (n.name)}<li>{n.label}{n.waits ? ` (${MCP.waits})` : ''}</li>{/each}
							</ul>
						</div>
					{/if}
					{#if names.some((n) => !n.waits)}
						<Checkbox id="mcp-api-unpublished" label={MCP.unpublished} hint={MCP.unpublishedHint} bind:checked={unpublished} />
					{/if}
				</fieldset>
			{:else}
			<fieldset>
				<legend>{MCP.scopeTitle}</legend>
				{#if types.length === 0}
					<p class="muted">{MCP.noTypes}</p>
				{:else}
					<Checkbox id="mcp-limited" label={MCP.scopeSome} hint={limited ? undefined : MCP.scopeAll} bind:checked={limited} />
					{#if limited}
						<div class="types">
							{#each types as t (t.type)}
								<Checkbox
									id="mcp-type-{t.type}"
									label={t.label}
									hint={can(t)}
									checked={chosen[t.type] === true}
									onchange={(on) => (chosen = { ...chosen, [t.type]: on })}
								/>
							{/each}
						</div>
					{/if}
					{#if types.some((t) => t.read)}
						<Checkbox id="mcp-unpublished" label={MCP.unpublished} hint={MCP.unpublishedHint} bind:checked={unpublished} />
					{/if}
				{/if}
			</fieldset>
			{/if}
			<Button type="submit" variant="primary" icon="plus" loading={creating}>{MCP.create}</Button>
		</form>
	</section>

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
	.fresh {
		border-color: var(--color-state-warning);
	}
	form {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-stack);
		inline-size: 100%;
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		font-weight: 600;
	}
	.types {
		padding-inline-start: var(--space-gap-stack);
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		gap: 0 var(--space-gap-stack);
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
	.secret {
		overflow-wrap: anywhere;
		min-inline-size: 0;
	}
	.ask {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.warn {
		margin: 0;
		font-weight: 600;
	}
	.muted {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		color: var(--color-state-success);
	}
</style>
