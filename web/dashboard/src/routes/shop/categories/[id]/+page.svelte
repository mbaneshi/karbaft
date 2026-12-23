<script lang="ts">
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';
</script>

<Editor type="shop_category" id={page.params.id ?? ''} list="/shop/categories" listLabel={SHOP.categories} />
