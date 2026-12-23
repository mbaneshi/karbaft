<script lang="ts">
	import { Select, TextField, Toggle } from '$lib/components';
	import Textarea from '$lib/widgets/Textarea.svelte';
	import { STUDIO } from './messages';
	import { DRAWINGS, type Filled, GROUNDS, hasNumber, SLOTS } from './template';

	/** The words and choices of one template page. `refused` is the slot the server would not take, and why. */
	let { page = $bindable(), refused, onchange }: { page: Filled; refused?: { slot: string; text: string }; onchange: () => void } = $props();

	/** The source line is asked for once the page states a number; words already there stay in sight. */
	const slots = $derived(SLOTS[page.layout].filter((s) => s !== 'source' || hasNumber(page) || !!page.slots.source || refused?.slot === s));
	const error = (slot: string) => (refused?.slot === slot ? refused.text : undefined);
	const write = (slot: string, words: string) => {
		page.slots = { ...page.slots, [slot]: words };
		onchange();
	};
</script>

{#each slots as slot (slot)}
	{#if slot === 'body'}
		<Textarea id="studio-slot-{slot}" label={STUDIO.slot(slot)} field={{ maxLength: 1500 }} error={error(slot)} bind:value={() => page.slots[slot] ?? '', (v) => write(slot, String(v ?? ''))} />
	{:else}
		<TextField
			id="studio-slot-{slot}"
			label={STUDIO.slot(slot)}
			hint={slot === 'source' ? STUDIO.sourceHint : undefined}
			error={error(slot)}
			maxlength={200}
			dir="auto"
			bind:value={() => page.slots[slot] ?? '', (v) => write(slot, String(v ?? ''))}
		/>
	{/if}
{/each}
<Select
	id="studio-ground"
	label={STUDIO.background}
	options={GROUNDS.map((g) => ({ value: g, label: STUDIO.ground(g) }))}
	bind:value={() => page.ground, (v) => ((page.ground = v as Filled['ground']), onchange())}
/>
{#if page.layout === 'cover'}
	<Select
		id="studio-drawing"
		label={STUDIO.drawing}
		options={['none', ...DRAWINGS].map((d) => ({ value: d, label: STUDIO.drawingName(d) }))}
		bind:value={() => page.drawing, (v) => ((page.drawing = v), onchange())}
	/>
{:else if page.layout === 'body'}
	<Toggle id="studio-number" label={STUDIO.pageNumber} bind:checked={() => page.number, (v) => ((page.number = v), onchange())} />
{/if}
