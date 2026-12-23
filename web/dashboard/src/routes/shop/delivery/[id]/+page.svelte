<script lang="ts">
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { ORDERS } from '../../messages';
</script>

<Editor type="shop_delivery_method" id={page.params.id ?? ''} list="/shop/delivery" listLabel={ORDERS.delivery} />
