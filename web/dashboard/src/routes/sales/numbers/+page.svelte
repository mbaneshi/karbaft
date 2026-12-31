<script lang="ts">
	import type { ViewNode } from '$lib/api/views';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { screenRead } from '$lib/api/reads';
	import { EmptyState, ErrorPanel, Skeleton } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';
	import { draws, fill, SCREENS } from '$lib/screens';
	import type { Item, ReadProvider } from '$lib/view/reads';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import { isForbidden } from '$lib/view/screenState.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import type { EntityInfo } from '$lib/types';
	import { crmInfo } from '../../crm/data';
	import { SALES } from '../messages';
	import { activityParts, dealParts } from './parts';
	import type { ActivityNumbers, DealNumbers } from './reads';

	/**
	 * The sales numbers (#377) from their screen document: two reads the CRM
	 * makes on the server, one by the right on deals and one by the right on
	 * activities. A part whose read is refused is left to the view tree, which
	 * says once that something is hidden. A read that broke feeds many parts, so
	 * it is said once here: what is missing, why, and "again". They are left out
	 * until it answers, and what did answer stays where it is meanwhile.
	 */
	const DEALS = 'crm.sales_numbers';
	const ACTS = 'crm.sales_activity';
	type Asked<T> = { data?: T; error?: unknown };

	let info = $state.raw<Record<string, EntityInfo> | null>();
	/** The site's modules could not be asked: nothing else was. */
	let failure = $state.raw<unknown>();
	/** Asked once more after a failure: what is on the screen stays, the error's place says it reads. */
	let again = $state(false);
	let deals = $state.raw<Asked<DealNumbers>>({});
	let acts = $state.raw<Asked<ActivityNumbers>>({});

	const ask = <T,>(name: string): Promise<Asked<T>> => screenRead<T>(name).then((data) => ({ data }), (error: unknown) => ({ error }));
	const broken = (a: Asked<unknown>) => a.error !== undefined && !isForbidden(a.error);
	const waits = (a: Asked<unknown>) => a.data === undefined && a.error === undefined;

	/** Asks what has not answered yet or broke; what is on the screen stays. */
	async function load() {
		const [askDeals, askActs] = [waits(deals) || broken(deals), waits(acts) || broken(acts)];
		failure = undefined;
		if (askDeals) deals = {};
		if (askActs) acts = {};
		try {
			info ??= await crmInfo();
		} catch (e) {
			failure = e;
			return;
		}
		if (!info) return;
		if (askDeals) void ask<DealNumbers>(DEALS).then((a) => (deals = a));
		if (askActs) void ask<ActivityNumbers>(ACTS).then((a) => (acts = a));
	}
	void load();
	function retry() {
		again = true;
		void load();
	}

	const off = $derived(info === null);
	const errors = $derived(failure !== undefined ? [failure] : [deals, acts].filter(broken).map((a) => a.error));
	const why = $derived([...new Set(errors.map((e) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)))].join(' '));
	const missing = $derived(failure !== undefined || errors.length > 1 ? SALES.bothUnread : broken(deals) ? SALES.dealsUnread : SALES.actsUnread);
	const waiting = $derived(!off && failure === undefined && (waits(deals) || waits(acts)));

	const items = $derived<Record<string, Item | undefined>>({
		[DEALS]: deals.data && dealParts(deals.data, info?.crm_opportunity, !!acts.data),
		[ACTS]: acts.data && activityParts(acts.data)
	});
	const refused = $derived<Record<string, unknown>>({ [DEALS]: broken(deals) ? undefined : deals.error, [ACTS]: broken(acts) ? undefined : acts.error });
	const reads: ReadProvider = {
		// A promise either way: the tree counts the parts that read by their promises,
		// and tells "some hidden" from "no access" by that count.
		item: ({ from }) => (items[from] ? Promise.resolve(items[from]) : Promise.reject(refused[from])),
		records: () => {
			throw new Error('the sales numbers list no records');
		},
		items: () => []
	};

	/** Parts that go with the deals though they read nothing, or read the activities, themselves. */
	const WITH_DEALS = ['commercial', 'basis'];
	const gone = (n: ViewNode): boolean =>
		(!!n.bind && !items[n.bind.from] && !refused[n.bind.from]) ||
		(WITH_DEALS.includes(n.id) && !deals.data) ||
		(n.id === 'sources' && !info?.crm_opportunity?.schema.properties?.acquisition_source);
	/** The node without the parts that cannot be drawn, nor the frames left empty by that. */
	const kept = (n: ViewNode): ViewNode | undefined => {
		if (gone(n)) return undefined;
		if (!n.children?.length) return n;
		const children = n.children.flatMap((c) => kept(c) ?? []);
		return children.length ? { ...n, children } : undefined;
	};

	const doc = $derived(
		fill(SCREENS['sales-numbers'], {
			goal: deals.data && SALES.ofGoal(deals.data.numbers.goal),
			since: deals.data && SALES.conversionBasis(jalali(deals.data.numbers.since)),
			noMessages: acts.data?.activity.reply_rate === null ? SALES.noMessages : undefined
		})
	);
	const head = $derived(doc.children!.filter((n) => n.type === 'view-head'));
	const parts = $derived(doc.children!.filter((n) => n.type !== 'view-head').flatMap((n) => kept(n) ?? []));
	/** Whole, so that the tree can say "no access" for the page; in two where something stands between. */
	const whole = $derived(!off && !waiting && errors.length === 0);
	const some = $derived(!!deals.data || !!acts.data);
</script>

<ScreenRefused screen="sales-numbers" ok={draws(SCREENS['sales-numbers'])}>
	{#if whole}
		<ViewTree root={{ ...doc, children: [...head, ...parts] }} {reads} />
	{:else}
		<ViewTree root={{ ...doc, children: head }} {reads} />
		{#if off}
			<EmptyState title={SALES.off} icon="power" />
		{:else if waiting && !again}
			<Skeleton lines={8} />
		{:else}
			<div class="broken">
				{#if waiting}
					<div role="status" aria-busy="true">
						<span class="kit-visually-hidden">{KIT.loading}</span>
						<Skeleton lines={3} />
					</div>
				{:else}
					<ErrorPanel title={missing} message={why} onretry={retry} />
				{/if}
			</div>
			{#if some}<ViewTree root={{ ...doc, children: parts }} {reads} />{/if}
		{/if}
	{/if}
</ScreenRefused>

<style>
	.broken {
		margin-block-end: var(--space-gap-section);
	}
</style>
