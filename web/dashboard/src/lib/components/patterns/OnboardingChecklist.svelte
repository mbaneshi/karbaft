<script lang="ts">
	import { untrack } from 'svelte';
	import { base } from '$app/paths';
	import type { OnboardingStep } from '$lib/api/onboarding';
	import { ONBOARDING as T } from '$lib/messages/onboarding';
	import Badge from '../Badge.svelte';
	import Button from '../Button.svelte';
	import { faDigits } from '../digits';
	import Icon from '../Icon.svelte';
	import { cheered, isLater, later, setCheered, skip, skipped } from './onboardingStore';
	import { phrase } from '$lib/phrase';

	/**
	 * The owner's first-run checklist (FD-27 pattern, #202). The page fetches
	 * the steps; the card only draws them and remembers, in this browser, what
	 * the owner skipped, whether the finished line was shown, and «بعداً».
	 * It is help, never an alarm: it has no error state of its own.
	 * `remember={false}` (the catalog gallery) neither reads nor writes the
	 * browser, so a preview is side-effect-free.
	 * A step in `review` (a pack's sample, #365) says so and offers, beside
	 * editing it, to keep it as it is (`onconfirm`, which the page sends to
	 * the server); without `onconfirm` only the edit link shows.
	 */
	let {
		steps,
		remember = true,
		onconfirm
	}: { steps: OnboardingStep[]; remember?: boolean; onconfirm?: (key: OnboardingStep['key']) => Promise<void> } = $props();

	let confirming = $state<string | null>(null);
	let confirmError = $state('');
	async function keep(s: OnboardingStep) {
		if (!onconfirm) return;
		confirming = s.key;
		confirmError = '';
		try {
			await onconfirm(s.key);
		} catch {
			confirmError = T.keepFailed;
		} finally {
			confirming = null;
		}
	}

	const uid = $props.id();
	/** Fixed at mount: a card either remembers or it does not. */
	const persist = untrack(() => remember);
	let skips = $state(persist ? skipped() : []);
	let hidden = $state(persist && isLater());
	/** The finished line was shown on an earlier visit. */
	let seenFinished = $state(persist && cheered());

	const closed = (s: OnboardingStep) => s.done || (s.skippable && skips.includes(s.key));
	const total = $derived(steps.length);
	const count = $derived(steps.filter(closed).length);
	const allClosed = $derived(total > 0 && count === total);

	$effect(() => {
		if (allClosed) {
			// Only once it was really drawn, not while «بعداً» hides it.
			if (persist && !hidden) setCheered(true);
		} else {
			// A step reopened (page unpublished, post deleted): the list returns.
			if (persist) setCheered(false);
			seenFinished = false;
		}
	});

	function skipStep(s: OnboardingStep) {
		if (persist) skip(s.key);
		if (!skips.includes(s.key)) skips = [...skips, s.key];
	}
	function postpone() {
		if (persist) later();
		hidden = true;
	}
</script>

{#if !hidden && total > 0 && !(allClosed && seenFinished)}
	<!-- A group, not a landmark: a page may show this next to other regions and the finished line has no title. -->
	<div class="card" role={allClosed ? undefined : 'group'} aria-labelledby={allClosed ? undefined : `${uid}-title`} data-testid="onboarding">
		{#if allClosed}
			<p class="finished" data-testid="onboarding-finished">
				<Icon name="check-circle" weight="fill" size={22} />{T.finished}
			</p>
		{:else}
			<header>
				<div class="head">
					<h2 id="{uid}-title" class="title">{T.title}</h2>
					<p class="progress">{phrase(T.progress, { n: faDigits(count), total: faDigits(total) })}</p>
				</div>
				<Button variant="quiet" onclick={postpone}>{T.later}</Button>
			</header>
			<div class="bar" aria-hidden="true"><span style:inline-size="{(count / total) * 100}%"></span></div>
			<ul>
				{#each steps as s (s.key)}
					{@const isClosed = closed(s)}
					<li class:closed={isClosed}>
						<span class="mark" aria-hidden="true">
							{#if isClosed}<Icon name="check-circle" weight="fill" size={22} />{:else}<span class="ring"></span>{/if}
						</span>
						<span class="label">
							<span class="kit-visually-hidden">{isClosed ? T.closed : T.open}: </span>{T.steps[s.key]}
							{#if !isClosed && s.review}<Badge tone="info">{T.sample}</Badge>{/if}
						</span>
						{#if !isClosed}
							<span class="actions">
								{#if !s.places?.length}
									<a class="do" href="{base}{s.href}">{s.review ? T.review : T.doIt}<span class="kit-visually-hidden"> {T.steps[s.key]}</span></a>
								{/if}
								{#if s.review && onconfirm}
									<Button loading={confirming === s.key} disabled={confirming !== null && confirming !== s.key} onclick={() => keep(s)}>
										{s.key === 'privacy' ? T.keepPrivacy : s.key === 'booking_hours' ? T.keepBooking : s.key === 'permit' ? T.keepPermit : s.key === 'food_facts' || s.key === 'craft_facts' ? T.keepFacts : T.keep}<span class="kit-visually-hidden"> {T.steps[s.key]}</span>
									</Button>
								{/if}
								{#if s.skippable}
									<Button variant="quiet" onclick={() => skipStep(s)}>
										{T.skip}<span class="kit-visually-hidden"> {T.steps[s.key]}</span>
									</Button>
								{/if}
							</span>
							{#if s.places?.length}
								<ul class="places" aria-label={T.steps[s.key]}>
									{#each s.places as p (p.href)}
										<li><a class="do" href="{base}{p.href}">{p.title || T.settingsPlaces[p.href] || p.href}</a></li>
									{/each}
								</ul>
							{/if}
						{/if}
					</li>
				{/each}
			</ul>
			{#if confirmError}<p class="error" role="alert">{confirmError}</p>{/if}
			<a class="guide" href="{base}/guide">{T.guide}</a>
		{/if}
	</div>
{/if}

<style>
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-section);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	.head {
		min-inline-size: 0;
	}
	.title {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.progress {
		margin: 0.15rem 0 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.bar {
		block-size: 0.4rem;
		border-radius: var(--radius-control);
		background: var(--color-border-default);
		overflow: hidden;
	}
	.bar span {
		display: block;
		block-size: 100%;
		background: var(--color-state-success);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem var(--space-gap-inline);
		padding-block: 0.35rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	li:first-child {
		border-block-start: 0;
	}
	.mark {
		flex: none;
		display: grid;
		place-items: center;
		color: var(--color-state-success);
	}
	.ring {
		display: block;
		inline-size: 1.25rem;
		block-size: 1.25rem;
		border: 2px solid var(--color-border-strong);
		border-radius: 50%;
		box-sizing: border-box;
	}
	.label {
		flex: 1 1 14rem;
		min-inline-size: 0;
	}
	li.closed .label {
		color: var(--color-text-muted);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem;
	}
	.places {
		flex-basis: 100%;
		flex-direction: row;
		flex-wrap: wrap;
	}
	.places li {
		border: 0;
		padding: 0;
	}
	.do {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-block-size: var(--size-touch);
		min-inline-size: var(--size-touch);
		padding-inline: 1rem;
		box-sizing: border-box;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		text-decoration: none;
	}
	.do:hover {
		background: var(--color-surface-hover);
	}
	.do:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
	.guide {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		color: var(--color-text-brand);
		font-size: var(--font-size-sm);
		overflow-wrap: anywhere;
	}
	.guide:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.finished {
		display: flex;
		align-items: center;
		gap: var(--space-gap-inline);
		margin: 0;
		color: var(--color-state-success);
		font-weight: 600;
	}
</style>
