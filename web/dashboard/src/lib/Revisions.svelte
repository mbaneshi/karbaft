<script lang="ts">
	import { jalali } from './jalali';
	import { REVISION_EVENTS, UI } from '$lib/messages/ui';
	import type { Revision } from './types';

	let {
		revisions,
		onrestore
	}: { revisions: Revision[]; onrestore: (data: Record<string, unknown>) => void } = $props();
</script>

<section class="revisions">
	<h2>{UI.revisions}</h2>
	{#if revisions.length === 0}
		<p>{UI.empty}</p>
	{:else}
		<ul>
			{#each revisions as r (r.version + r.event + r.at)}
				<li>
					<time datetime={r.at}>{jalali(r.at)}</time>
					<span>{r.actor}</span>
					<span>{REVISION_EVENTS[r.event] ?? r.event}</span>
					{#if r.data && r.event !== 'deleted'}
						<button type="button" onclick={() => onrestore(r.data)}>{UI.restore}</button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</section>
