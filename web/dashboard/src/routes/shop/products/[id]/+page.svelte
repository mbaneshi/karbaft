<script lang="ts">
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';
</script>

<Editor type="shop_product" id={page.params.id ?? ''} list="/shop" listLabel={SHOP.products} />
