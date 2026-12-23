<script lang="ts">
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';
</script>

<Editor type="shop_request" id={page.params.id ?? ''} list="/shop/requests" listLabel={SHOP.requests} />
