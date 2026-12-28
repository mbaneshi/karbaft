<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import { fieldMessage } from '$lib/messages';
	import { SETTINGS } from '$lib/messages/settings';
	import { isShown, orderedFields } from './schemaFields';
	import type { Errors, FieldSchema, ObjectSchema } from './types';
	import Boolean from './widgets/Boolean.svelte';
	import { isAddedWidget, widgetComponent } from './widgets/registry';
	import BaleLink from './widgets/BaleLink.svelte';
	import Blocks from './widgets/Blocks.svelte';
	import Items from './widgets/Items.svelte';
	import SchemaForm from './SchemaForm.svelte';
	import { fillDefaults, isNullable } from './entityPayload';
	import { under } from './pointers';
	import { UI } from '$lib/messages/ui';

	let {
		schema,
		value = $bindable(),
		errors = {},
		errorCodes = {},
		busy = false,
		bare = false,
		idPrefix = '',
		note,
		reset,
		onsubmit
	}: {
		schema: ObjectSchema;
		value: Record<string, unknown>;
		errors?: Errors;
		/** JSON pointer to the failing schema keyword; shown as Persian text, preferred over `errors`. */
		errorCodes?: Errors;
		busy?: boolean;
		/** Nested use: fields only, no `<form>` or save button. */
		bare?: boolean;
		/** Keeps element ids unique when forms are nested. */
		idPrefix?: string;
		/** A line shown under a field (where its value comes from), by field name. */
		note?: (name: string) => string | undefined;
		/** Overrides how «بازگشت به پیش‌فرض» works: when it shows, and what it does (default: shown while a value is held; sets null). */
		reset?: { show: (name: string) => boolean; apply: (name: string) => void };
		onsubmit?: (value: Record<string, unknown>) => void;
	} = $props();

	// Nested forms get their object from a parent that doesn't know this schema.
	// svelte-ignore state_referenced_locally
	if (bare) fillDefaults(schema, value);

	// Ordered by `x-order`, `x-hidden` left out; `x-show-when` is checked per render.
	const fields = $derived(orderedFields(schema));

	/** The built-in names a schema may set in `x-widget`; `multi`, `items`, `ref` and `group` come from the field's shape, never by name. */
	const WIDGETS = ['text', 'textarea', 'datetime', 'date', 'image', 'link', 'color', 'number', 'boolean', 'select', 'markdown', 'bale_link', 'blocks', 'image_file', 'answers'];
	/** The field's JSON type without `null` (an optional field is `["boolean", "null"]`). */
	const typeOf = (f: FieldSchema) => (Array.isArray(f.type) ? f.type.find((t) => t !== 'null') : f.type);
	/** A string allowed this long is prose: it gets several lines. */
	const LONG_TEXT = 300;
	/**
	 * Widget from `x-widget`: a built-in name, or one added with `registerWidget` (`widgets/registry.ts`);
	 * otherwise inferred from the JSON type. Unknown falls back to text.
	 */
	function widgetFor(field: FieldSchema): string {
		if (field['x-ref']) return 'ref';
		// An amount in the site's currency (`x-money`): its own field, never the plain number.
		if (field['x-money'] === true) return 'money';
		const w = field['x-widget'];
		if (w !== undefined && (WIDGETS.includes(w) || isAddedWidget(w))) return w;
		if (w === undefined) {
			const type = typeOf(field);
			if (type === 'object' && field.properties) return 'group';
			if (type === 'array' && field.items?.enum) return 'multi';
			if (type === 'array' && itemSchemaOf(field)) return 'items';
			if (field.enum) return 'select';
			if (type === 'boolean') return 'boolean';
			if (type === 'number' || type === 'integer') return 'number';
			if ((field.maxLength ?? 0) >= LONG_TEXT) return 'textarea';
		}
		return 'text';
	}

	/** The object schema of an array's items, following a local `#/$defs/<name>` reference. */
	function itemSchemaOf(field: FieldSchema): ObjectSchema | undefined {
		const items = field.items;
		if (!items) return undefined;
		const ref = items.$ref?.match(/^#\/\$defs\/(.+)$/)?.[1];
		// The item's own form needs the definitions too: it may hold a list of its own.
		const def = ref ? schema.$defs?.[ref] : undefined;
		if (ref) return def && { ...def, $defs: schema.$defs };
		return items as ObjectSchema;
	}

	/** Whether anything under `v` is set: a group shows open then. */
	function holds(v: unknown): boolean {
		if (v !== null && typeof v === 'object') return Object.values(v).some(holds);
		return v !== null && v !== undefined && v !== '';
	}
	// A group is open at first only when it holds a value; after that the owner opens and closes it.
	// svelte-ignore state_referenced_locally
	const openAtFirst = Object.fromEntries(fields.map(([name]) => [name, holds(value[name])]));

	function submit(e: SubmitEvent) {
		e.preventDefault();
		onsubmit?.($state.snapshot(value));
	}
</script>

{#snippet body()}
	{#each fields.filter(([, f]) => isShown(f, value)) as [name, field] (name)}
		{@const id = `${idPrefix}f-${name}`}
		{@const label = field['x-label'] ?? name}
		{@const code = errorCodes[`/${name}`]}
		{@const error = code ? fieldMessage(code, field.minLength) : errors[`/${name}`]}
		{@const widget = widgetFor(field)}
		{@const required = !field.readOnly && (schema.required ?? []).includes(name)}
		{#if widget === 'blocks'}
			<Blocks
				{id}
				{label}
				{field}
				bind:value={value[name] as { sections: [] }}
				errorCodes={under(errorCodes, `/${name}`)}
			/>
		{:else if widget === 'items'}
			<Items
				{id}
				{label}
				itemSchema={itemSchemaOf(field)!}
				bind:value={value[name] as Record<string, unknown>[]}
				errorCodes={under(errorCodes, `/${name}`)}
				{error}
				hint={field['x-hint']}
			/>
		{:else if widget === 'group'}
			<details class="group" open={openAtFirst[name]} data-group={name}>
				<summary>{label}</summary>
				{#if field['x-hint']}<p class="hint">{field['x-hint']}</p>{/if}
				<SchemaForm
					bare
					idPrefix="{id}-"
					schema={field as ObjectSchema}
					bind:value={value[name] as Record<string, unknown>}
					errorCodes={under(errorCodes, `/${name}`)}
				/>
			</details>
		{:else if widget === 'bale_link'}
			<BaleLink {id} {label} {error} bind:value={value[name] as string | null} />
		{:else if widget === 'boolean'}
			<Boolean {id} {label} hint={field['x-hint']} {error} bind:value={value[name] as boolean} />
		{:else}
			{@const Widget = widgetComponent(widget)}
			{#if field.readOnly && widget !== 'textarea'}
				<!-- Filled by the system: every control in it is off; a textarea stays readable. -->
				<fieldset class="system" disabled>
					<Widget {id} {label} {field} {error} bind:value={value[name]} />
				</fieldset>
			{:else}
				<Widget {id} {label} {field} {error} {required} bind:value={value[name]} />
			{/if}
		{/if}
		{#if (widget === 'boolean' || widget === 'number' || widget === 'money' || widget === 'multi') && isNullable(field) && (reset ? reset.show(name) : value[name] != null)}
			<div class="reset">
				<Button variant="quiet" onclick={() => (reset ? reset.apply(name) : (value[name] = null))}>{UI.resetToDefault}</Button>
			</div>
		{/if}
		{@const line = note?.(name)}
		{#if line}<p class="source" data-field-source={name}>{line}</p>{/if}
	{/each}
{/snippet}

{#if bare}
	<div class="bare">{@render body()}</div>
{:else}
	<form class="schema-form" novalidate onsubmit={submit}>
		{@render body()}
		<div class="actions">
			<Button type="submit" variant="primary" loading={busy}>{SETTINGS.save}</Button>
		</div>
	</form>
{/if}

<style>
	.schema-form,
	.bare {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}
	.system {
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	.reset {
		margin-block-end: 0.25rem;
	}
	.group {
		margin-block-end: var(--space-gap-stack);
		padding-inline: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.group > summary {
		min-block-size: var(--size-touch);
		padding-block: 0.6rem;
		font-weight: 600;
		cursor: pointer;
	}
	.group[open] > summary {
		margin-block-end: var(--space-gap-inline);
	}
	.hint {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.source {
		margin: calc(-1 * var(--space-gap-stack) + 0.25rem) 0 var(--space-gap-stack);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.actions {
		display: flex;
		gap: var(--space-gap-inline);
	}
</style>
