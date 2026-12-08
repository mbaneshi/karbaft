<script lang="ts">
	/** Test harness for kit components that take snippets (dialog, sheet, tooltip, tabs, page header). */
	import { untrack } from 'svelte';
	import { Dialog, PageHeader, Sheet, Tabs, Tooltip, Button } from '..';

	let { which, open = false }: { which: 'dialog' | 'sheet' | 'tooltip' | 'tabs' | 'header'; open?: boolean } = $props();
	let isOpen = $state(untrack(() => open));
	let tab = $state('a');
</script>

<div dir="rtl">
	{#if which === 'dialog'}
		<button type="button" onclick={() => (isOpen = true)}>open</button>
		<Dialog bind:open={isOpen} title="عنوان گفتگو" description="توضیح">
			<p>بدنه</p>
			{#snippet actions()}<Button onclick={() => (isOpen = false)}>تأیید</Button>{/snippet}
		</Dialog>
		<p data-testid="state">{isOpen ? 'open' : 'closed'}</p>
	{:else if which === 'sheet'}
		<Sheet bind:open={isOpen} title="برگه" side="bottom"><p>محتوای برگه</p></Sheet>
		<p data-testid="state">{isOpen ? 'open' : 'closed'}</p>
	{:else if which === 'tooltip'}
		<Tooltip text="راهنما">
			{#snippet children(props)}<button {...props}>trigger</button>{/snippet}
		</Tooltip>
	{:else if which === 'tabs'}
		<Tabs label="بخش‌ها" bind:value={tab} items={[{ value: 'a', label: 'الف' }, { value: 'b', label: 'ب' }]}>
			{#snippet panel(v)}<p>پنل {v}</p>{/snippet}
		</Tabs>
		<p data-testid="state">{tab}</p>
	{:else}
		<PageHeader title="سرصفحه" description="یک خط">
			{#snippet actions()}<Button variant="primary">کار</Button>{/snippet}
		</PageHeader>
	{/if}
</div>
