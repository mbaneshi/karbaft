<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api/core';
	import { runCommand } from '$lib/api/commands';
	import { orderedFields } from '$lib/schemaFields';
	import { entityPayload, fillDefaults } from '$lib/entityPayload';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { PATTERNS } from '$lib/messages/patterns';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { Errors } from '$lib/types';
	import Button from '../Button.svelte';
	import DatePicker from '../DatePicker.svelte';
	import Dialog from '../Dialog.svelte';
	import Field from '../Field.svelte';
	import NumberField from '../NumberField.svelte';
	import Select from '../Select.svelte';
	import TextField from '../TextField.svelte';
	import Toggle from '../Toggle.svelte';
	import type { CommandRunner, EntityDescription, EntityField } from './types';

	/**
	 * The entity form pattern (FD-27): creates or edits one entity through its
	 * own commands (`entity.commands`), never by writing rows. The server
	 * validates; its field errors (`error_codes`, pointers `/data/<field>`)
	 * appear under the field, a summary is announced, and focus moves to the
	 * first field to fix. Fields come from the description (`fields`, kit
	 * controls) or from a JSON schema (`schema`, the existing `SchemaForm`).
	 */
	let {
		entity,
		id,
		version,
		value = {},
		title = '',
		run = (name, input) => runCommand(name, input),
		idPrefix = 'ef-',
		autofocus = false,
		onsaved,
		ondeleted,
		oncancel,
		onreload,
		onchange,
		unsaved = false,
		folded = [],
		foldedLabel = '',
		prepare
	}: {
		entity: EntityDescription;
		/** Absent: create. */
		id?: string;
		version?: number;
		/** The entity's full current `data`; fields the form does not show are kept as they are. */
		value?: Record<string, unknown>;
		/** The row's name, for the delete confirmation. */
		title?: string;
		run?: CommandRunner;
		idPrefix?: string;
		/** Focus the first field on mount (when the form replaces what had focus, as in a sheet). */
		autofocus?: boolean;
		onsaved?: (r: { id: string; version: number; data: Record<string, unknown> }) => void;
		ondeleted?: () => void;
		oncancel?: () => void;
		/** Offered after a version conflict. */
		onreload?: () => void;
		/** Called with a copy of the draft on mount and after every edit (a live preview reads it). */
		onchange?: (draft: Record<string, unknown>) => void;
		/** `value` is not what is saved (a restored revision): save is offered at once. */
		unsaved?: boolean;
		/** Schema fields shown in one closed list under the others (still on screen, still saved). */
		folded?: string[];
		foldedLabel?: string;
		/** Fills what the person may leave empty, just before the command is sent. */
		prepare?: (data: Record<string, unknown>) => Promise<Record<string, unknown>>;
	} = $props();

	let foldOpen = $state(false);
	const part = (inFold: boolean) => ({
		...entity.schema,
		properties: Object.fromEntries(Object.entries(entity.schema.properties ?? {}).filter(([n]) => folded.includes(n) === inFold))
	});

	const isNew = $derived(id === undefined);
	const command = $derived(isNew ? entity.commands.create : entity.commands.update);

	type Draft = Record<string, unknown>;
	function initial(): Draft {
		if (!entity.fields) {
			const d = $state.snapshot(value) as Draft;
			// A new row starts as the server would fill it: a switch whose default is on is on.
			if (id === undefined) {
				for (const [name, f] of Object.entries(entity.schema.properties ?? {})) {
					if (d[name] === undefined && f.default !== undefined) d[name] = structuredClone(f.default);
				}
			}
			fillDefaults(entity.schema, d);
			return d;
		}
		const d: Draft = {};
		for (const f of entity.fields) d[f.name] = start(f, value[f.name]);
		return d;
	}
	function start(f: EntityField, v: unknown): unknown {
		switch (f.kind) {
			case 'number':
			case 'rial':
				return typeof v === 'number' ? v : null;
			case 'date':
				return typeof v === 'string' && v ? v.slice(0, 10) : null;
			case 'boolean':
				return v === true;
			default:
				return v === null || v === undefined ? '' : String(v);
		}
	}

	let draft = $state<Draft>(untrack(initial));
	let ver = $state(untrack(() => version ?? 0));
	let errorCodes = $state<Errors>({});
	let failure = $state('');
	let conflict = $state(false);
	let busy = $state(false);

	$effect(() => {
		onchange?.($state.snapshot(draft) as Record<string, unknown>);
	});
	let confirming = $state(false);

	/**
	 * Cancel and Esc (#176): a form nothing was typed into closes at once; a
	 * changed one asks first. The baseline is the draft once the fields have
	 * mounted (widgets may normalise it), and again after each save.
	 */
	let baseline = $state('');
	const snapshot = () => JSON.stringify($state.snapshot(draft));
	/** Nothing to save yet. A new record can always be saved: the errors then say what is missing. */
	const pristine = $derived(!isNew && !unsaved && baseline !== '' && JSON.stringify(draft) === baseline);

	let actionRow = $state<HTMLElement>();
	/**
	 * A field already on screen but under the bar counts as visible to the
	 * browser, so focusing it does not scroll: bring it clear ourselves. Not
	 * a switch, tick box or button while it is being pressed: it would move away
	 * under the pointer, and the press would do nothing.
	 */
	let pressing = false;
	function clearOfBar(e: FocusEvent) {
		const field = e.target as HTMLElement;
		if (!actionRow || actionRow.contains(field) || (pressing && !field.matches('textarea, input:not([type="checkbox"], [type="radio"])'))) return;
		const box = field.getBoundingClientRect();
		const top = actionRow.getBoundingClientRect().top;
		if (box.bottom > top && box.top < top + actionRow.offsetHeight) field.scrollIntoView({ block: 'center' });
	}
	let discarding = $state(false);
	function cancel() {
		if (!oncancel) return;
		if (snapshot() === baseline) oncancel();
		else discarding = true;
	}
	/**
	 * Esc acts like Cancel. An open list, menu or date picker owns Esc first:
	 * its popup is portalled (the key never reaches the form) or its focused
	 * control says `aria-expanded="true"`; a handled key is `defaultPrevented`.
	 * Once the form takes Esc it stops there, so a sheet around the form
	 * (whose Esc listener sits on the document) does not close as well. While
	 * a question is open, Esc belongs to the question.
	 */
	function onkeydown(e: KeyboardEvent) {
		if (e.key !== 'Escape' || e.defaultPrevented || !oncancel || busy || discarding || confirming) return;
		if ((e.target as HTMLElement | null)?.closest?.('[aria-expanded="true"]')) return;
		e.preventDefault();
		e.stopPropagation();
		cancel();
	}

	/** The command's `data`: the full original, with the form's fields on top; empty fields are left out. */
	function payload(): Record<string, unknown> {
		const form = $state.snapshot(draft) as Draft;
		if (!entity.fields) return entityPayload(entity.schema, form, value);
		const out: Draft = { ...value };
		for (const f of entity.fields) {
			const v = form[f.name];
			if (v === '' || v === null || v === undefined) delete out[f.name];
			else out[f.name] = typeof v === 'string' && f.kind !== 'textarea' ? v.trim() : v;
		}
		return out;
	}

	/** The fields as they stand on screen: the form's own order (`x-order`), the folded ones last. */
	const fieldNames = $derived.by(() => {
		if (entity.fields) return entity.fields.map((f) => f.name);
		const names = orderedFields(entity.schema).map(([n]) => n);
		return [...names.filter((n) => !folded.includes(n)), ...names.filter((n) => folded.includes(n))];
	});
	const control = (name: string) => document.getElementById(`${idPrefix}f-${name}`);

	async function fail(e: unknown) {
		if (!(e instanceof Problem)) {
			failure = NETWORK_ERROR;
			return;
		}
		if (e.status === 422 && e.error_codes) {
			errorCodes = Object.fromEntries(Object.entries(e.error_codes).map(([k, v]) => [k.replace(/^\/data(?=\/|$)/, ''), v]));
			// An address is the one field whose pattern we can put in words.
			if (errorCodes['/slug'] === 'pattern') errorCodes['/slug'] = 'slug';
		}
		conflict = e.code === 'entity.conflict';
		const root = errorCodes[''];
		failure = root ? fieldMessage(root) : e.code === 'validation.failed' ? PATTERNS.fixErrors : problemMessage(e);
		if (folded.some((n) => errorCodes[`/${n}`])) foldOpen = true;
		await tick();
		const first = fieldNames.find((n) => errorCodes[`/${n}`]);
		// A form that is gone moves no focus: the one after it may have a field by the same name.
		if (first && actionRow) control(first)?.focus();
	}

	/**
	 * Saves the form with `patch` on top, as the save button would: field
	 * errors land under the fields. A save that fails leaves the patched
	 * fields as they were. Returns whether it saved.
	 */
	export async function saveWith(patch: Draft): Promise<boolean> {
		if (!command || busy) return false;
		const before = Object.fromEntries(Object.keys(patch).map((k) => [k, draft[k]]));
		Object.assign(draft, patch);
		const ok = await save();
		if (!ok) Object.assign(draft, before);
		return ok;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		// Enter in a field submits the form even while the button is disabled.
		if (!pristine) await save();
	}

	async function save(): Promise<boolean> {
		if (!command || busy) return false;
		busy = true;
		failure = '';
		errorCodes = {};
		conflict = false;
		try {
			const data = prepare ? await prepare(payload()) : payload();
			if (isNew) {
				const r = await run(command, { data });
				onsaved?.({ id: String(r.id), version: Number(r.version), data });
			} else {
				const r = await run(command, { id, data, version: ver });
				ver = Number(r.version);
				baseline = snapshot();
				onsaved?.({ id: id!, version: ver, data });
			}
			return true;
		} catch (err) {
			await fail(err);
			return false;
		} finally {
			busy = false;
		}
	}

	async function remove() {
		const name = entity.commands.delete;
		if (!name || !id) return;
		busy = true;
		failure = '';
		try {
			await run(name, { id, version: ver });
			confirming = false;
			ondeleted?.();
		} catch (err) {
			confirming = false;
			await fail(err);
		} finally {
			busy = false;
		}
	}

	onMount(() => {
		baseline = snapshot();
		// The first one a person can fill: a field the system fills is off or read-only.
		if (autofocus) fieldNames.map(control).find((el) => el?.matches(':enabled:not([readonly])'))?.focus();
	});

	const err = (name: string) => {
		const code = errorCodes[`/${name}`];
		return code ? fieldMessage(code) : undefined;
	};
</script>

<svelte:window onpointerup={() => (pressing = false)} onpointercancel={() => (pressing = false)} />

<!-- Esc from any field inside the form is Cancel; the fields stay the interactive elements. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form class="entity-form" onpointerdown={() => (pressing = true)} onfocusin={clearOfBar} novalidate aria-label={isNew ? PATTERNS.newTitle(entity.label) : PATTERNS.editTitle(entity.label)} onsubmit={submit} {onkeydown}>
	{#if failure}
		<div class="failure" role="alert">
			<p>{failure}</p>
			{#if conflict && onreload}<Button onclick={onreload}>{PATTERNS.reload}</Button>{/if}
		</div>
	{/if}

	<!-- With no command to save with, the record is read, not edited. -->
	<fieldset class="whole" disabled={!command}>
	{#if !entity.fields && folded.length}
		<SchemaForm schema={part(false)} bind:value={draft} {errorCodes} bare idPrefix={idPrefix} />
		<details class="fold" bind:open={foldOpen}>
			<summary>{foldedLabel}</summary>
			<SchemaForm schema={part(true)} bind:value={draft} {errorCodes} bare idPrefix={idPrefix} />
		</details>
	{:else if !entity.fields}
		<SchemaForm schema={entity.schema} bind:value={draft} {errorCodes} bare idPrefix={idPrefix} />
	{:else}
		{#each entity.fields as f (f.name)}
			{@const fid = `${idPrefix}f-${f.name}`}
			{#if f.kind === 'number' || f.kind === 'rial'}
				<NumberField
					id={fid}
					label={f.label}
					bind:value={draft[f.name] as number | null}
					hint={f.kind === 'rial' ? (f.hint ?? PATTERNS.rial) : f.hint}
					error={err(f.name)}
					required={f.required}
				/>
			{:else if f.kind === 'date'}
				<DatePicker id={fid} label={f.label} bind:value={draft[f.name] as string | null} hint={f.hint} error={err(f.name)} required={f.required} />
			{:else if f.kind === 'select'}
				<Select id={fid} label={f.label} options={f.options ?? []} bind:value={draft[f.name] as string} hint={f.hint} error={err(f.name)} required={f.required} />
			{:else if f.kind === 'boolean'}
				<Toggle id={fid} label={f.label} bind:checked={draft[f.name] as boolean} />
			{:else if f.kind === 'textarea'}
				<Field id={fid} label={f.label} hint={f.hint} error={err(f.name)} required={f.required}>
					{#snippet control({ id: cid, describedby, invalid })}
						<textarea
							id={cid}
							class="kit-input"
							rows="4"
							aria-describedby={describedby}
							aria-invalid={invalid || undefined}
							aria-required={f.required || undefined}
							bind:value={draft[f.name] as string}
						></textarea>
					{/snippet}
				</Field>
			{:else}
				<TextField id={fid} label={f.label} bind:value={draft[f.name] as string} hint={f.hint} error={err(f.name)} required={f.required} />
			{/if}
		{/each}
	{/if}
	</fieldset>

	<div class="actions" bind:this={actionRow}>
		{#if command}
			<span class="save">
				<Button type="submit" variant="primary" loading={busy} disabled={pristine}>{PATTERNS.save}</Button>
			</span>
		{/if}
		{#if oncancel}<Button variant="quiet" onclick={cancel}>{PATTERNS.cancel}</Button>{/if}
		{#if !isNew && entity.commands.delete}
			<span class="spacer"></span>
			<span class="delete">
				<Button variant="quiet" icon="trash" disabled={busy} onclick={() => (confirming = true)}>
					<span class="delete-label">{PATTERNS.delete}</span>
				</Button>
			</span>
		{/if}
	</div>
</form>

{#if oncancel}
	<Dialog bind:open={discarding} title={PATTERNS.discardTitle} description={PATTERNS.discardText}>
		{#snippet actions()}
			<Button variant="primary" onclick={() => (discarding = false)}>{PATTERNS.keepEditing}</Button>
			<Button
				variant="quiet"
				onclick={() => {
					discarding = false;
					oncancel?.();
				}}>{PATTERNS.discard}</Button
			>
		{/snippet}
	</Dialog>
{/if}

{#if !isNew && entity.commands.delete}
	<Dialog bind:open={confirming} title={PATTERNS.confirmDelete(title || entity.label)} description={PATTERNS.confirmDeleteText}>
		{#snippet actions()}
			<Button variant="quiet" onclick={() => (confirming = false)}>{PATTERNS.cancel}</Button>
			<Button variant="danger" loading={busy} onclick={remove}>{PATTERNS.confirmYes}</Button>
		{/snippet}
	</Dialog>
{/if}

<style>
	.whole {
		display: contents;
	}
	.entity-form {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}
	.fold summary {
		cursor: pointer;
		min-block-size: var(--size-touch);
		display: flex;
		align-items: center;
		color: var(--color-text-muted);
	}
	.failure {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-radius: var(--radius-card);
		color: var(--color-state-danger);
	}
	.failure p {
		margin: 0;
	}
	/* Save stays within reach on a long record: the row sticks to the bottom
	   of what scrolls (not the viewport, so an on-screen keyboard is fine). At
	   the end of the form it sits in its own place and covers nothing. */
	.actions {
		position: sticky;
		inset-block-end: 0;
		z-index: 1;
		display: flex;
		gap: var(--space-gap-inline);
		align-items: center;
		padding-block: var(--space-gap-stack) calc(var(--space-gap-stack) + env(safe-area-inset-bottom));
		background: var(--color-surface-raised);
		border-block-start: 1px solid var(--color-border-default);
	}
	.save {
		display: flex;
		flex-direction: column;
	}
	.spacer {
		flex: 1;
	}
	.delete {
		color: var(--color-state-danger);
	}
	.delete :global(.btn) {
		color: inherit;
	}
	/* A field scrolled to by the browser stops clear of the bar. */
	.entity-form :global(:is(input, textarea, select, [contenteditable])) {
		scroll-margin-block-end: calc(var(--size-touch) + 2 * var(--space-gap-stack));
	}
	@media (max-width: 40rem) {
		.save {
			flex: 1;
		}
		.spacer {
			flex: 0;
		}
		.delete-label {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}
	textarea.kit-input {
		padding-block: 0.5rem;
		resize: vertical;
	}
</style>
