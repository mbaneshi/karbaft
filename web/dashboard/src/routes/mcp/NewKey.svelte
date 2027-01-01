<script lang="ts">
	import { createApiKey, createMcpKey, type ApiName, type McpType, type NewMcpKey } from '$lib/api/mcp';
	import { Button, Checkbox, Ltr, TextField } from '$lib/components';
	import { MCP } from './messages';
	import { message } from './refusal';

	/** A new key: the form, and the key just made, shown this once. */
	let {
		types,
		names,
		fresh = $bindable(null),
		onmade,
		make = createMcpKey,
		makeForProgram = createApiKey
	}: {
		types: McpType[];
		names: ApiName[];
		fresh?: NewMcpKey | null;
		onmade: () => unknown;
		make?: typeof createMcpKey;
		makeForProgram?: typeof createApiKey;
	} = $props();

	let error = $state('');
	let label = $state('');
	let limited = $state(false);
	let unpublished = $state(false);
	let chosen = $state<Record<string, boolean>>({});
	let creating = $state(false);
	let program = $state(false);
	let allowed = $state<Record<string, boolean>>({});
	let freshForProgram = $state(false);
	let copyNote = $state('');

	const address = $derived(`${location.origin}${freshForProgram ? '/v1/api/openapi.json' : '/v1/mcp'}`);
	const shown = $derived(names.filter((n) => unpublished || !n.unpublished_only));
	const granting = $derived(shown.filter((n) => allowed[n.name]));
	const picked = $derived(types.filter((t) => chosen[t.type]).map((t) => t.type));

	async function create(e: SubmitEvent) {
		e.preventDefault();
		error = '';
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
				? await makeForProgram(label.trim(), granting.map((n) => n.name), unpublished)
				: await make(label.trim(), limited ? picked : undefined, unpublished);
			freshForProgram = forProgram;
			copyNote = '';
			label = '';
			limited = false;
			unpublished = false;
			chosen = {};
			program = false;
			allowed = {};
			await onmade();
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

	function can(t: McpType): string {
		return [t.read && MCP.can.read, t.propose && MCP.can.propose].filter(Boolean).join('، ');
	}
</script>

{#if error}<p class="error" role="alert">{error}</p>{/if}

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
</style>
