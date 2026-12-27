<script lang="ts">
	import { ICONS, MORE_SPRITE, SPRITE, symbolId, type IconWeight } from './icons';

	/**
	 * One icon from the shared sprite (a vendored Phosphor subset, the same
	 * file the public site's `icon()` uses). `size` is in px; an unknown name
	 * or a weight the sprite lacks renders nothing.
	 */
	let {
		name,
		size = 20,
		label,
		weight = 'regular'
	}: { name: string; size?: number; label?: string; weight?: IconWeight } = $props();
	const icon = $derived(ICONS[name]);
	const id = $derived(icon?.weights.includes(weight) ? symbolId(name, weight) : undefined);
</script>

{#if icon && id}
	<svg
		class="icon"
		class:flip={icon.flip}
		class:mirror={name === 'chevron-start' || name === 'chevron-end'}
		width={size}
		height={size}
		role={label ? 'img' : undefined}
		aria-label={label}
		aria-hidden={label ? undefined : 'true'}
		focusable="false"
		data-icon={id}><use href="{icon.more ? MORE_SPRITE : SPRITE}#{id}" /></svg
	>
{/if}

<style>
	.icon {
		flex: none;
		display: block;
	}
	:global([dir='rtl']) .flip {
		transform: scaleX(-1);
	}
	/* `chevron-start` and `chevron-end` are drawn for right-to-left pages. */
	:global([dir='ltr']) .mirror {
		transform: scaleX(-1);
	}
</style>
