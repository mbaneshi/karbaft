<script lang="ts">
	import Icon from '../Icon.svelte';
	import { colorMode } from '../mode.svelte';
	import { KIT } from '$lib/messages/kit';

	const dark = $derived(colorMode.current === 'dark');
</script>

<button type="button" class="kit-icon-btn" aria-label={dark ? KIT.toLight : KIT.toDark} title={dark ? KIT.toLight : KIT.toDark} onclick={() => colorMode.toggle()}>
	<Icon name={dark ? 'sun' : 'moon'} />
</button>
