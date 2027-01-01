<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { LessonLinks } from '$lib/components/patterns';
	import { SCREEN_LESSONS } from '$lib/lessons';
	import { WALLET } from '$lib/wallet';
	import Topup from './Topup.svelte';
</script>

<PageHeader title={WALLET.title}>
	{#snippet actions()}
		<LessonLinks ids={SCREEN_LESSONS.wallet} />
	{/snippet}
</PageHeader>

<Topup />
