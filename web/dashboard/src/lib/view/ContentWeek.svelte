<script lang="ts">
	import { onDestroy } from 'svelte';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { siteInfo } from '$lib/api/site';
	import { Badge, Button, Checkbox, DatePicker, Dialog, ErrorPanel, Link, Select, Skeleton } from '$lib/components';
	import { DATE_TAG } from '$lib/i18n';
	import { jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { WEEK } from '../../routes/content/messages';
	import { SITE, cancel, choices, due, loadWeek, look, move, plan, publishNow, shift, tone, type Look, type Planned, type Week } from '../../routes/content/week/logic';

	import { useScreen } from './screenState.svelte';

	/** One week of the plan, Saturday first, one column so a phone shows it whole. */
	let {
		weekOf = loadWeek,
		siteOf = siteInfo,
		lookAt = look,
		add = plan,
		shiftTo = move,
		remove = cancel,
		send = publishNow,
		mayOpen = () => true,
		closed = $bindable(true)
	}: { weekOf?: typeof loadWeek; siteOf?: typeof siteInfo; lookAt?: typeof look; add?: typeof plan; shiftTo?: typeof move; remove?: typeof cancel; send?: typeof publishNow; mayOpen?: () => boolean; closed?: boolean } = $props();
	let week = $state<Week | null>(null);
	/** Whether the site has a Bale bot to send with. */
	let bot = $state(false);
	let asked = $state<string | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	let planning = $state(false);
	let moving = $state<Planned | null>(null);
	let moveOpen = $state(false);
	let post = $state('');
	let channel = $state<string>(SITE);
	let day = $state<string | null>(null);
	let formError = $state('');
	let busy = $state(false);
	let publishing = $state<Planned | null>(null);
	let publishOpen = $state(false);
	let seen = $state<Look | null>(null);
	let checked = $state(false);

	const weekday = new Intl.DateTimeFormat(DATE_TAG === 'fa-IR-u-ca-persian' ? 'fa-IR' : DATE_TAG, { weekday: 'long', timeZone: 'UTC' });
	const dayName = (d: string) => weekday.format(new Date(`${d}T12:00:00Z`));
	const message = (e: unknown) => {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		return Object.values(e.errors ?? {})[0] ?? problemMessage(e);
	};
	const options = $derived(week ? choices(week, channel).map((p) => ({ value: p.id, label: p.title })) : []);

	/** Only the latest question may write: a slow answer for the one before must not stand in its place. */
	let latest = 0;
	async function load(of: string | null) {
		const mine = ++latest;
		failure = '';
		try {
			const [read, site] = await Promise.all([weekOf(of), siteOf()]);
			if (mine !== latest) return;
			bot = site.bale_bot;
			week = read;
		} catch (e) {
			if (mine === latest) failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load(asked);
	});

	// A send ends a few seconds after the confirm: read the week until it has.
	$effect(() => {
		const all = week ? [...week.missed, ...week.days.flatMap((d) => d.items)] : [];
		if (!all.some((i) => i.state === 'sending')) return;
		const timer = setTimeout(() => void load(asked), 3000);
		return () => clearTimeout(timer);
	});

	async function openPublish(item: Planned) {
		if (!mayOpen()) return;
		publishing = item;
		seen = null;
		checked = false;
		formError = '';
		publishOpen = true;
		try {
			seen = await lookAt(item.post_id);
		} catch (e) {
			formError = `${WEEK.failed} ${message(e)}`;
		}
	}

	/** One tap, one send: `busy` is set before anything is awaited. */
	async function confirm() {
		const item = publishing;
		if (busy || !item || !seen || (item.state === 'unclear' && !checked)) return;
		busy = true;
		formError = '';
		try {
			await send(item, seen);
			publishOpen = false;
		} catch (e) {
			formError = `${WEEK.failed} ${message(e)}`;
			// The post may have changed: show it as it is before another try.
			seen = await lookAt(item.post_id).catch(() => null);
		}
		await load(asked);
		busy = false;
	}

	function openPlan(on: string) {
		if (!mayOpen()) return;
		post = '';
		channel = SITE;
		day = on;
		formError = '';
		planning = true;
	}

	function openMove(item: Planned) {
		if (!mayOpen()) return;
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
		if (post && day) void change(() => add(post, channel, day!), () => (planning = false));
	}

	function submitMove(e: SubmitEvent) {
		e.preventDefault();
		if (moving && day) void change(() => shiftTo(moving!.id, day!), () => (moveOpen = false));
	}

	/** Opens the window that plans a post: the head's button (a document's `asks: "new"`, the hand page's own). */
	export const startNew = () => openPlan(week!.today);

	const screen = useScreen();
	const answer = {
		run: startNew,
		busy: false,
		get off() {
			return !week;
		}
	};
	$effect(() => {
		closed = !week;
	});
	screen.answers.set('new', answer);
	// The head's button stood back until there was something to answer it.
	screen.held = false;
	onDestroy(() => {
		if (screen.answers.get('new') === answer) screen.answers.delete('new');
	});
</script>

{#snippet card(item: Planned, dated: boolean)}
	<li class="item">
		<div class="head">
			<Link href="{base}/e/post/{encodeURIComponent(item.post_id)}"><span dir="auto">{item.title}</span></Link>
			<Badge>{item.channel === 'bale' ? WEEK.bale : WEEK.site}</Badge>
			<Badge tone={tone(item.state)}>{WEEK.states[item.state] ?? item.state}</Badge>
			{#if dated}<span class="muted">{dayName(item.day)} {jalaliDay(item.day)}</span>{/if}
		</div>
		<p class="text" dir="auto">{item.text}</p>
		{#if item.state === 'refused'}<p>{WEEK.refusedHelp}</p>{/if}
		{#if item.state === 'unclear'}<p>{WEEK.unclearHelp}</p>{/if}
		{#if item.state !== 'done' && item.state !== 'sending'}
			<div class="actions">
				{#if week && due(item, week.today)}
					{#if item.channel === 'bale' && !week.channel}
						<Link href="{base}/e/channel_profile">{WEEK.noChannelButton}</Link>
					{:else if item.channel === 'bale' && !bot}
						<span class="muted">{WEEK.noBot}</span>
					{:else}
						<Button variant="primary" onclick={() => void openPublish(item)}>{WEEK.publish}</Button>
					{/if}
				{/if}
				<Button onclick={() => openMove(item)}>{WEEK.move}</Button>
				<Button onclick={() => void change(() => remove(item.id), () => {})}>{WEEK.remove}</Button>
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
		<Select id="week-channel" label={WEEK.channel} options={[{ value: SITE, label: WEEK.site }, { value: 'bale', label: WEEK.bale }]} bind:value={channel} onchange={() => (post = '')} />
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

<Dialog bind:open={publishOpen} title={WEEK.publishTitle}>
	{#if publishing && seen}
		<div class="preview" data-testid="publish-preview">
			<p><strong>{WEEK.goesTo}</strong></p>
			<ul>
				{#if publishing.channel === SITE || !seen.published}<li>{WEEK.site}</li>{/if}
				{#if publishing.channel === 'bale'}<li>{WEEK.bale} <bdi dir="ltr">{week?.handle}</bdi></li>{/if}
			</ul>
			{#if publishing.channel === 'bale' && !seen.published}<p>{WEEK.siteFirst}</p>{/if}
			<p><strong>{WEEK.theText}</strong></p>
			<p class="whole" dir="auto">{seen.text}</p>
			{#if publishing.channel === 'bale'}<p class="muted">{WEEK.noTakeBack}</p>{/if}
			{#if publishing.state === 'unclear'}
				<Checkbox id="week-checked" label={WEEK.looked} bind:checked />
			{/if}
		</div>
	{:else if !formError}
		<Skeleton lines={4} />
	{/if}
	{#if formError}<p role="alert">{formError}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (publishOpen = false)}>{WEEK.cancel}</Button>
		<Button variant="primary" loading={busy} disabled={!seen || (publishing?.state === 'unclear' && !checked)} onclick={() => void confirm()}>{WEEK.confirm}</Button>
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
	.preview {
		display: grid;
		gap: var(--space-gap-stack);
	}
	ul {
		margin: 0;
	}
	.whole {
		white-space: pre-line;
		overflow-wrap: anywhere;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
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
