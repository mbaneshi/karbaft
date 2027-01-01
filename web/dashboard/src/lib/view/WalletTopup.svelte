<script lang="ts">
	import type { topup } from '$lib/api/wallet';
	import Topup from '../../routes/wallet/Topup.svelte';

	/** A whole piece, the wallet's own form: it opens the payment, leaves for the gateway, and says what became of it. */
	let { open }: { open?: typeof topup } = $props();
</script>

<Topup {open} />
