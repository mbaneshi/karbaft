<script lang="ts">
	import { untrack } from 'svelte';
	import NumberField from '$lib/components/NumberField.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { KIT } from '$lib/messages/kit';
	import { session } from '$lib/session.svelte';
	import { majorText, parseMajor, unitLabel } from '$lib/money';
	import type { FieldSchema } from '$lib/types';

	/**
	 * A field marked `x-money`: a whole number of minor units of the site's
	 * currency (`session.currency`, from `/v1/site/info`). While the currency
	 * is not known it shows the number without a unit and stays off; on a rial
	 * site it is the number field it always was, with «ریال» beside the label;
	 * on any other it is typed in major units (`19,99`) and kept as cents. A
	 * record that states its own currency (an order) is shown read-only by
	 * its own screen, never through this field.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(null),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: number | null; error?: string; required?: boolean } = $props();

	const currency = $derived(session.currency);
	const unit = $derived(unitLabel(currency));
	const shown = $derived(unit ? `${label} (${unit})` : label);

	// What is typed in major units; follows the value when it changes from outside.
	let text = $state(untrack(() => (typeof value === 'number' ? majorText(value, session.currency || 'EUR') : '')));
	let typed = $state(false);
	$effect(() => {
		if (typed) return;
		text = typeof value === 'number' ? majorText(value, currency || 'EUR') : '';
	});
	const own = $derived(text.trim() !== '' && parseMajor(text, currency) === null ? KIT.notANumber : '');

	function oninput() {
		typed = true;
		value = text.trim() === '' ? null : parseMajor(text, currency);
	}
</script>

{#if currency === ''}
	<NumberField {id} {label} {required} bind:value {error} steppers={false} disabled />
{:else if currency === 'IRR'}
	<NumberField {id} label={shown} {required} bind:value {error} min={field.minimum} max={field.maximum} hint={field['x-hint']} steppers={false} />
{:else}
	<!-- The schema's hint speaks of rial and toman; it is left out for any other currency. -->
	<TextField {id} label={shown} {required} bind:value={text} error={error || own} inputmode="decimal" {oninput} />
{/if}
