<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, Button, DatePicker, Dialog, ErrorPanel, Link, PageHeader, Select, Skeleton } from '$lib/components';
	import { LOCALE } from '$lib/i18n';
	import { jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { WEEK } from '../messages';
	import { cancel, choices, loadWeek, move, plan, shift, tone, type Planned, type Week } from './logic';

	/** One week of the plan, Saturday first, one column so a phone shows it whole. */
	let week = $state<Week | null>(null);
	let asked = $state<string | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	let planning = $state(false);
	let moving = $state<Planned | null>(null);
	let moveOpen = $state(false);
	let post = $state('');
	let channel = $state('site');
	let day = $state<string | null>(null);
	let formError = $state('');
	let busy = $state(false);

	const weekday = new Intl.DateTimeFormat(LOCALE === 'en' ? 'en-GB' : 'fa-IR', { weekday: 'long', timeZone: 'UTC' });
	const dayName = (d: string) => weekday.format(new Date(`${d}T12:00:00Z`));
	const message = (e: unknown) => {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		return Object.values(e.errors ?? {})[0] ?? problemMessage(e);
	};
	const options = $derived(week ? choices(week, channel).map((p) => ({ value: p.id, label: p.title })) : []);

	async function load(of: string | null) {
		failure = '';
		try {
			week = await loadWeek(of);
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load(asked);
	});

	function openPlan(on: string) {
		post = '';
		channel = 'site';
		day = on;
		formError = '';
		planning = true;
	}

	function openMove(item: Planned) {
		moving = item;
		day = item.day < (week?.today ?? '') ? (week?.today ?? null) : item.day;
		formError = '';
		moveOpen = true;
	}

	/** Runs one change, shows its refusal on the form, and reads the week again. */
	async function change(run: () => Promise<unknown>, done: () => void) {
		busy = true;
		formError = '';
		try {
			await run();
			done();
			await load(asked);
		} catch (e) {
			formError = `${WEEK.failed} ${message(e)}`;
		} finally {
			busy = false;
		}
	}

	function submitPlan(e: SubmitEvent) {
		e.preventDefault();
		if (post && day) void change(() => plan(post, channel, day!), () => (planning = false));
	}

	function submitMove(e: SubmitEvent) {
		e.preventDefault();
		if (moving && day) void change(() => move(moving!.id, day!), () => (moveOpen = false));
	}
</script>

<PageHeader title={WEEK.title} description={WEEK.intro}>
	{#snippet actions()}
		<Button variant="primary" icon="plus" disabled={!week} onclick={() => openPlan(week!.today)}>{WEEK.plan}</Button>
	{/snippet}
</PageHeader>

{#snippet card(item: Planned, dated: boolean)}
	<li class="item">
		<div class="head">
			<Link href="{base}/e/post/{encodeURIComponent(item.post_id)}"><span dir="auto">{item.title}</span></Link>
			<Badge>{item.channel === 'bale' ? WEEK.bale : WEEK.site}</Badge>
			<Badge tone={tone(item.state)}>{WEEK.states[item.state] ?? item.state}</Badge>
			{#if dated}<span class="muted">{dayName(item.day)} {jalaliDay(item.day)}</span>{/if}
		</div>
		<p class="text" dir="auto">{item.text}</p>
		{#if item.state !== 'done' && item.state !== 'sending'}
			<div class="actions">
				<Button onclick={() => openMove(item)}>{WEEK.move}</Button>
				<Button onclick={() => void change(() => cancel(item.id), () => {})}>{WEEK.remove}</Button>
			</div>
		{/if}
	</li>
{/snippet}

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !week}
	<Skeleton lines={7} />
{:else}
	<nav class="actions">
		<Button onclick={() => (asked = shift(week!.days[0].day, -7))}>{WEEK.previous}</Button>
		<Button onclick={() => (asked = null)}>{WEEK.thisWeek}</Button>
		<Button onclick={() => (asked = shift(week!.days[0].day, 7))}>{WEEK.next}</Button>
	</nav>
	{#if formError && !planning && !moveOpen}<p role="alert">{formError}</p>{/if}
	{#if !week.posts.length}
		<p>{WEEK.noPosts} <Link href="{base}/e/post/new">{WEEK.newPost}</Link></p>
	{/if}
	{#if !week.channel}
		<p class="muted">{WEEK.noChannel} <Link href="{base}/e/channel_profile">{WEEK.setChannel}</Link></p>
	{/if}

	{#if week.missed.length}
		<section data-testid="missed">
			<h2>{WEEK.missed}</h2>
			<ul class="list">
				{#each week.missed as item (item.id)}
					{@render card(item, true)}
				{/each}
			</ul>
		</section>
	{/if}

	{#each week.days as d (d.day)}
		<section data-testid="day">
			<h2>{dayName(d.day)} {jalaliDay(d.day)} {#if d.day === week.today}<Badge tone="info">{WEEK.today}</Badge>{/if}</h2>
			{#if d.items.length}
				<ul class="list">
					{#each d.items as item (item.id)}
						{@render card(item, false)}
					{/each}
				</ul>
			{:else}
				<p class="muted">{WEEK.emptyDay}</p>
			{/if}
		</section>
	{/each}
{/if}

<Dialog bind:open={planning} title={WEEK.plan}>
	<form id="week-plan" onsubmit={submitPlan}>
		<Select id="week-channel" label={WEEK.channel} options={[{ value: 'site', label: WEEK.site }, { value: 'bale', label: WEEK.bale }]} bind:value={channel} onchange={() => (post = '')} />
		<Select id="week-post" label={WEEK.post} {options} bind:value={post} required />
		<DatePicker id="week-day" label={WEEK.day} bind:value={day} min={week?.today} required />
		{#if formError}<p role="alert">{formError}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (planning = false)}>{WEEK.cancel}</Button>
		<Button variant="primary" type="submit" form="week-plan" loading={busy} disabled={!post || !day}>{WEEK.save}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={moveOpen} title={WEEK.moveTitle}>
	<form id="week-move" onsubmit={submitMove}>
		<DatePicker id="week-move-day" label={WEEK.day} bind:value={day} min={week?.today} required />
		{#if formError}<p role="alert">{formError}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (moveOpen = false)}>{WEEK.cancel}</Button>
		<Button variant="primary" type="submit" form="week-move" loading={busy}>{WEEK.moveSave}</Button>
	{/snippet}
</Dialog>

<style>
	form,
	section,
	.list,
	.item {
		display: grid;
		gap: var(--space-gap-stack);
	}
	section {
		margin-block-start: var(--space-gap-stack);
	}
	h2,
	p {
		margin: 0;
	}
	h2 {
		font-size: var(--font-size-md);
	}
	.muted {
		color: var(--color-text-muted);
	}
	.list {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.item {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.head,
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.text {
		white-space: pre-line;
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
</style>
