<script lang="ts">
	/**
	 * The rows of a list drawn as cards: the title, and every shown column that
	 * has a kind (kinds.ts). A picture is the card's picture, the first money its
	 * value, a yes or no a badge, a reference a line under the title. Everything
	 * else is in the row's detail. It draws rows only: loading, empty, failed,
	 * search, filters and pages are the table's own.
	 */
	import type { Row } from '$lib/api/daftar';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import PhotoCard from '../PhotoCard.svelte';
	import { cellText } from './format';
	import { pictureOf, wordsOf, type Tone } from './kinds';
	import type { TableColumn } from './table';

	let {
		label,
		rows,
		columns,
		titleColumn,
		rowHref,
		onrowopen
	}: {
		label: string;
		rows: Row[];
		/** The columns shown, in order. */
		columns: TableColumn[];
		titleColumn?: string;
		/** Where a row leads: the card is then one link. */
		rowHref?: (row: Row) => string;
		onrowopen: (row: Row) => void;
	} = $props();

	const title = $derived(columns.find((c) => c.key === titleColumn) ?? columns[0]);

	/** A list with no picture column has no picture area: «no photo» on every card would be noise. */
	const pictured = $derived(columns.some((c) => c.show?.as === 'image'));

	function card(row: Row) {
		const name = row.cells[title.key];
		let image: { src: string; alt: string } | null = null;
		let value = '';
		const notes: string[] = [];
		const badges: { text: string; tone?: Tone }[] = [];
		for (const c of columns) {
			const show = c.show;
			if (!show || c === title) continue;
			const cell = row.cells[c.key];
			const v = cell?.state === 'value' ? cell.value : null;
			if (show.as === 'image') {
				image ??= pictureOf(v, show, 480);
				continue;
			}
			const words = wordsOf(v, show);
			if (!words) continue;
			if (show.as === 'money' && !value) value = words;
			else if (show.as === 'money') notes.push(`${c.label}: ${words}`);
			else if (show.as === 'reference') notes.push(words);
			else {
				const tone = words === show.yes.text ? show.yes.tone : show.no.tone;
				// A bare «yes» says nothing on a card, and two of them would be one.
				badges.push({ text: show.named ? words : `${c.label}: ${words}`, tone });
			}
		}
		return {
			title:
				name?.state === 'masked' ? KIT_DATA.masked : name?.state === 'value' && name.value !== null && name.value !== '' ? cellText(name, title.kind) : row.key,
			image: image?.src ?? null,
			alt: image?.alt ?? '',
			note: notes.join('، '),
			value,
			badges
		};
	}

	const cards = $derived(rows.map((row) => ({ row, ...card(row) })));
</script>

<ul class={['grid', !pictured && 'plain']} aria-label={label}>
	{#each cards as c, i (c.row.key)}
		<li>
			<PhotoCard title={c.title} href={rowHref?.(c.row)} image={c.image} alt={c.alt} note={c.note} value={c.value} badges={c.badges} />
			{#if !rowHref}<button type="button" class="open" data-r={i + 1} aria-label={c.title} onclick={() => onrowopen(c.row)}></button>{/if}
		</li>
	{/each}
</ul>

<style>
	.grid {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-gap-stack);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.grid > li {
		position: relative;
		display: grid;
		min-inline-size: 0;
		max-inline-size: 22rem;
	}
	.plain :global(.photo-card > .photo) {
		display: none;
	}
	/* The whole card is the button's target. */
	.open {
		position: absolute;
		inset: 0;
		padding: 0;
		background: transparent;
		border: 1px solid transparent;
		border-radius: var(--radius-card);
		cursor: pointer;
	}
	.open:hover {
		border-color: var(--color-border-strong);
	}
	.open:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	@media (min-width: 30rem) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(9.25rem, 1fr));
		}
	}
	@media (min-width: 48rem) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
		}
	}
</style>
