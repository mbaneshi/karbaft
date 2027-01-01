<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { confirmStep, onboarding, type OnboardingStep } from '$lib/api/onboarding';
	import { overview as bazdidOverview, type Overview as Visits } from '$lib/api/bazdid';
	import { siteOverview, type SiteOverview } from '$lib/api/overview';
	import { siteInfo } from '$lib/api/site';
	import { wallet } from '$lib/api/wallet';
	import { Badge, ErrorPanel, Icon, Link, Ltr, PageHeader, Skeleton } from '$lib/components';
	import { BarChart, StatCard } from '$lib/components/data';
	import { OnboardingChecklist } from '$lib/components/patterns';
	import { faDigits } from '$lib/components/digits';
	import { presetDays } from './bazdid/range';
	import FollowUps from './crm/FollowUps.svelte';
	import BriefCard from './BriefCard.svelte';
	import NewRequests from './fleet/NewRequests.svelte';
	import NextBookings from './NextBookings.svelte';
	import Funnel from './crm/Funnel.svelte';
	import { today } from '$lib/components/jalaliCalendar';
	import { jalali, jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { OVERVIEW as T } from '$lib/messages/overview';
	import type { WalletStatus } from '$lib/types';
	import { shopInfo } from './shop/data';

	/**
	 * The dashboard home: a site overview in the manner of a hosting
	 * console's project page. Status first (health, version, backup,
	 * migration), then the connected services, then money and visits. Each
	 * section loads on its own, so one failing endpoint never blanks the page.
	 */
	let site = $state('');
	let ov = $state<SiteOverview | null>(null);
	let ovError = $state('');
	let ownerOnly = $state(false);
	let money = $state<WalletStatus | null>(null);
	let moneyError = $state('');
	let visits = $state<Visits | null>(null);
	let visitsError = $state('');
	/** The first-run checklist is help: it draws only once it has loaded, and never an error. */
	let checklist = $state<OnboardingStep[] | null>(null);
	let attempt = $state(0);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	$effect(() => {
		void attempt;
		ovError = moneyError = visitsError = '';
		siteInfo().then(
			(s) => (site = s.site_name),
			() => {}
		);
		siteOverview().then(
			(o) => (ov = o),
			(e) => {
				if (e instanceof Problem && e.status === 403) ownerOnly = true;
				else ovError = message(e);
			}
		);
		onboarding().then(
			(o) => (checklist = o.steps),
			() => (checklist = null)
		);
		wallet().then(
			(w) => (money = w),
			(e) => (moneyError = message(e))
		);
		bazdidOverview(presetDays('7d', today())).then(
			(v) => (visits = v),
			(e) => (visitsError = message(e))
		);
	});

	/** «همین بماند» on a sample step (#365): the server answers the new list. */
	async function keepStep(key: OnboardingStep['key']) {
		checklist = (await confirmStep(key)).steps;
	}

	const retry = () => {
		attempt++;
	};

	const rtf = new Intl.RelativeTimeFormat('fa', { numeric: 'auto' });
	/** «۳ ساعت پیش», «دیروز», «۵ روز پیش». */
	function ago(iso: string): string {
		const mins = Math.round((Date.now() - Date.parse(iso)) / 60_000);
		if (mins < 60) return rtf.format(-Math.max(mins, 0), 'minute');
		const hours = Math.round(mins / 60);
		if (hours < 24) return rtf.format(-hours, 'hour');
		return rtf.format(-Math.round(hours / 24), 'day');
	}

	type Tone = 'success' | 'warning' | 'danger' | 'neutral' | 'info';
	const levelTone: Record<string, Tone> = { healthy: 'success', degraded: 'warning', critical: 'danger' };

	/** A shop's owner waits for word of orders; other sites have none to miss. */
	let shop = $state(false);
	$effect(() => {
		if (!ov?.alerts?.unheard) return;
		shopInfo().then(
			(s) => (shop = s !== null),
			() => (shop = false)
		);
	});

	/** Plain-word reasons behind a non-healthy level. */
	const reasons = $derived.by(() => {
		if (!ov) return [] as string[];
		const out = ov.health.checks.filter((c) => c.state !== 'ok').map((c) => T.checks[c.name] ?? c.name);
		if (ov.outbox.failed_24h > 0) out.push(`${faDigits(ov.outbox.failed_24h)} ${T.outboxFailed}`);
		if (ov.outbox.stuck) out.push(T.outboxStuck);
		if (ov.backup.overdue) out.push(T.backupOverdue);
		if (ov.alerts?.unheard) out.push(ov.alerts.no_provider ? T.alertsOurs : shop ? T.alertsUnheardShop : T.alertsUnheard);
		return out;
	});

	/** Where the health tile leads: the failed sends first, then the missing alert target (#321). */
	const healthHref = $derived.by(() => {
		if (!ov || !reasons.length) return undefined;
		if (ov.outbox.failed > 0) return `${base}/outbox`;
		if (ov.alerts?.unheard) return `${base}/settings/notify`;
		return undefined;
	});

	interface Service {
		key: string;
		label: string;
		icon: string;
		href: string;
		hint: string;
		state: string;
		tone: Tone;
	}
	const services = $derived.by((): Service[] => {
		if (!ov) return [];
		const s = ov.services;
		const on = (b: boolean): [string, Tone] => (b ? [T.connected, 'success'] : [T.notConfigured, 'neutral']);
		const [ai, aiTone] = on(s.ai.configured);
		const [sms, smsTone] = on(s.sms.configured);
		const [bale, baleTone]: [string, Tone] = s.bale.linked
			? [T.linked, 'success']
			: s.bale.own_bot
				? [T.ownBot, 'success']
				: [T.notLinked, 'neutral'];
		const [pay, payTone]: [string, Tone] = !s.payments.configured
			? [T.notConfigured, 'neutral']
			: s.payments.test_mode
				? [T.testMode, 'warning']
				: [T.connected, 'success'];
		const all = [
			{ key: 'ai', label: T.ai, icon: 'brain', href: '/settings/brain', hint: T.aiHint, state: ai, tone: aiTone },
			{ key: 'sms', label: T.sms, icon: 'device-mobile', href: '/end-users', hint: T.smsHint, state: sms, tone: smsTone },
			{ key: 'bale', label: T.bale, icon: 'chat', href: '/account', hint: T.baleHint, state: bale, tone: baleTone },
			{ key: 'payments', label: T.payments, icon: 'wallet', href: '/wallet', hint: T.paymentsHint, state: pay, tone: payTone }
		];
		// With no AI provider there is no assistant to offer on the home screen.
		return all.filter((x) => x.key !== 'ai' || s.ai.configured);
	});

	const week = $derived(visits?.trend.map((p) => ({ key: p.day, value: p.visitors })) ?? []);
	const todayVisitors = $derived(visits?.trend.at(-1)?.visitors ?? 0);
	const yesterdayVisitors = $derived(visits && visits.trend.length > 1 ? visits.trend[visits.trend.length - 2].visitors : null);
</script>

<PageHeader title={site || T.title} description={T.intro} />

{#if ov?.alerts?.unheard}
	<p class="unheard" role="status" data-testid="unheard">
		{#if ov.alerts.no_provider}
			{T.alertsOurs}
		{:else}
			<Link href="{base}/settings/notify">{T.alertsAsk}</Link>
		{/if}
	</p>
{/if}

<BriefCard warned={!ov || !!ov.alerts?.unheard} />

<NextBookings />

<NewRequests />

{#if checklist}
	<OnboardingChecklist steps={checklist} onconfirm={keepStep} />
{/if}

<section aria-labelledby="ov-status" class="block">
	<h2 id="ov-status" class="kit-visually-hidden">{T.statusHeading}</h2>
	{#if ownerOnly}
		<p class="note" data-testid="owner-only">{T.ownerOnly}</p>
	{:else if ovError}
		<ErrorPanel message={ovError} onretry={retry} />
	{:else if !ov}
		<div class="tiles"><Skeleton lines={4} height="3.5rem" /></div>
	{:else}
		<div class="tiles" data-testid="status">
			<svelte:element
				this={healthHref ? 'a' : 'div'}
				href={healthHref}
				class="tile"
				class:link={!!healthHref}
			>
				<span class="mark {levelTone[ov.health.level]}" aria-hidden="true">
					<span class="dots"><i></i><i></i><i></i></span>
				</span>
				<span class="text">
					<span class="label">{T.health}</span>
					<span class="value" data-testid="health">
						<Badge tone={levelTone[ov.health.level]}>{T.levels[ov.health.level]}</Badge>
					</span>
					{#each reasons as r (r)}<span class="sub">{r}</span>{/each}
				</span>
			</svelte:element>

			<div class="tile">
				<span class="mark" aria-hidden="true"><Icon name="squares" size={22} /></span>
				<span class="text">
					<span class="label">{T.version}</span>
					<span class="value"><Ltr text={faDigits(ov.version.version)} /></span>
					<span class="sub">{T.build}<Ltr text={ov.version.build.slice(0, 7)} code /></span>
				</span>
			</div>

			<div class="tile">
				<span class="mark" aria-hidden="true"><Icon name="database" size={22} /></span>
				<span class="text">
					<span class="label">{T.backup}</span>
					{#if ov.backup.last_at}
						<span class="value" title={jalali(ov.backup.last_at)}>
							{ago(ov.backup.last_at)}
							{#if ov.backup.overdue}<Badge tone="warning">{T.backupLate}</Badge>{/if}
						</span>
						<span class="sub">{jalali(ov.backup.last_at)}</span>
					{:else}
						<span class="value muted">{T.noBackup}</span>
					{/if}
				</span>
			</div>

			<div class="tile">
				<span class="mark" aria-hidden="true"><Icon name="list-checks" size={22} /></span>
				<span class="text">
					<span class="label">{T.migration}</span>
					{#if ov.migrations.last_version !== null}
						<span class="value">
							{T.migrationNumber(faDigits(ov.migrations.last_version))}
							{#if ov.migrations.applied < ov.migrations.carried}<Badge tone="danger">{T.migrationPending}</Badge>{/if}
						</span>
						{#if ov.migrations.last_at}<span class="sub">{jalali(ov.migrations.last_at)}</span>{/if}
					{:else}
						<span class="value muted">{T.noMigration}</span>
					{/if}
				</span>
			</div>
		</div>
	{/if}
</section>

<FollowUps />

<Funnel />

{#if ov}
	<section aria-labelledby="ov-services" class="block">
		<h2 id="ov-services">{T.servicesHeading}</h2>
		<ul class="services" data-testid="services">
			{#each services as s (s.key)}
				<li>
					<a class="service" href="{base}{s.href}">
						<span class="mark small" aria-hidden="true"><Icon name={s.icon} size={20} /></span>
						<span class="text">
							<span class="name">{s.label}</span>
							<span class="sub">{s.hint}</span>
							<span class="state"><Badge tone={s.tone}>{s.state}</Badge></span>
						</span>
					</a>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<section aria-labelledby="ov-activity" class="block">
	<h2 id="ov-activity">{T.activityHeading}</h2>
	<div class="stats" data-cards>
		<a class="card" href="{base}/wallet" data-testid="balance">
			{#if money}
				{#if money.mode === 'free'}
					<StatCard label={T.balance} value={0} format="rial" compare={false} hint={T.free} />
				{:else}
					<StatCard label={T.balance} value={money.available_rial} format="rial" compare={false} />
				{/if}
			{:else if moneyError}
				<span class="card-error">{T.balance}: {moneyError}</span>
			{:else}
				<Skeleton lines={2} />
			{/if}
		</a>
		<a class="card" href="{base}/usage" data-testid="spend">
			{#if ov}
				<StatCard
					label={T.monthSpend}
					value={ov.spend.month_rial}
					format="rial"
					compare={false}
					hint={T.since(jalaliDay(ov.spend.month_from))}
				/>
			{:else if ownerOnly || ovError}
				<span class="card-error">{T.monthSpend}: —</span>
			{:else}
				<Skeleton lines={2} />
			{/if}
		</a>
		<a class="card" href="{base}/bazdid" data-testid="today">
			{#if visits}
				<StatCard label={T.visitsToday} value={todayVisitors} previous={yesterdayVisitors} />
			{:else if visitsError}
				<span class="card-error">{T.visitsToday}: {visitsError}</span>
			{:else}
				<Skeleton lines={2} />
			{/if}
		</a>
		<a class="card" href="{base}/outbox" data-testid="failed">
			{#if ov}
				<StatCard
					label={T.failed}
					value={ov.outbox.failed}
					compare={false}
					hint={ov.outbox.pending
						? T.waiting(faDigits(ov.outbox.pending), jalali(ov.outbox.waiting_since ?? undefined))
						: ov.outbox.failed
							? T.failedSome
							: T.failedNone}
				/>
			{:else if ownerOnly || ovError}
				<span class="card-error">{T.failed}: —</span>
			{:else}
				<Skeleton lines={2} />
			{/if}
		</a>
	</div>

	<div class="chart" data-testid="week">
		{#if visits}
			<BarChart title={T.week} data={week} orientation="vertical" height={200} />
		{:else if visitsError}
			<ErrorPanel message={visitsError} onretry={retry} />
		{:else}
			<Skeleton lines={5} />
		{/if}
		<p class="more"><Link href="{base}/bazdid">{T.allVisits}</Link></p>
	</div>
</section>

<style>
	.unheard {
		margin: 0 0 var(--space-gap-section);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-state-warning);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		font-weight: 600;
	}
	.block {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
	}

	/* Status: a 2×2 grid of icon tiles, one column on phones. */
	.tiles {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 24rem), 1fr));
		gap: calc(var(--space-gap-stack) * 1.5) calc(var(--space-gap-stack) * 2);
	}
	.tile {
		display: flex;
		align-items: flex-start;
		gap: 0.9rem;
		padding: 0.25rem 0;
		color: inherit;
		text-decoration: none;
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.mark {
		flex: none;
		display: grid;
		place-items: center;
		inline-size: 3.5rem;
		block-size: 3.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		color: var(--color-text-muted);
	}
	.mark.small {
		inline-size: 2.5rem;
		block-size: 2.5rem;
		border-radius: var(--radius-control);
	}
	.mark.success {
		color: var(--color-state-success);
	}
	.mark.warning {
		color: var(--color-state-warning);
	}
	.mark.danger {
		color: var(--color-state-danger);
	}
	.dots {
		display: grid;
		grid-template-columns: repeat(3, 0.4rem);
		gap: 0.2rem;
	}
	.dots i {
		display: block;
		inline-size: 0.4rem;
		block-size: 0.4rem;
		border-radius: 50%;
		background: currentColor;
	}
	.text {
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
		min-inline-size: 0;
	}
	.label {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.value {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		font-size: var(--font-size-lg);
		font-weight: 600;
	}
	.value.muted {
		font-weight: 400;
		color: var(--color-text-muted);
	}
	.sub {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}

	/* Services: one row each, the state at the inline end. */
	.services {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 24rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.service {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		block-size: 100%;
		box-sizing: border-box;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		color: inherit;
		text-decoration: none;
	}
	.service .text {
		flex: 1;
	}
	.name {
		font-weight: 600;
	}
	.state {
		margin-block-start: 0.35rem;
	}

	/* Money and visits. */
	.stats {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	.card,
	.chart {
		display: block;
		color: inherit;
		text-decoration: none;
		border-radius: var(--radius-card);
	}
	.card {
		display: flex;
		flex-direction: column;
	}
	.card > :global(.stat) {
		flex: 1;
	}
	.more {
		margin: 0.5rem 0 0;
		font-size: var(--font-size-sm);
	}
	.card-error {
		display: block;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		color: var(--color-text-muted);
	}

	a.tile:hover .mark,
	.service:hover,
	.card:hover > :global(.stat) {
		border-color: var(--color-border-strong);
	}
	.service:hover {
		background: var(--color-surface-hover);
	}
	a.tile:focus-visible,
	.service:focus-visible,
	.card:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
