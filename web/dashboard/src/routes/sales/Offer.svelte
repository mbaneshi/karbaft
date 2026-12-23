<script lang="ts">
	import { onMount } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { listOffers, offerPreview, offerSent, readyOffer, saveOffer, withdrawOffer, type ContactWay, type Offer } from '$lib/api/crm';
	import { Button, DatePicker, ErrorPanel, NumberField, Select, TextField } from '$lib/components';
	import Field from '$lib/components/Field.svelte';
	import Image from '$lib/widgets/Image.svelte';
	import { faDigits } from '$lib/components/digits';
	import { jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '$lib/messages/sales';
	import { toUtc } from '$lib/widgets/datetime';
	import { dayIn, tomanEcho, tomanToRial } from '../crm/logic';
	import { CRM } from '../crm/messages';

	/**
	 * The offer of a deal: a draft a person writes, looks at as the client will
	 * see it, and only then makes ready. Nothing here sends anything: the
	 * person copies the address and, having sent it, says so.
	 */
	let {
		opportunity,
		tz,
		solution = '',
		current: state_ = $bindable(),
		onchange = () => {},
		onsent = () => {}
	}: {
		opportunity: string;
		tz: string;
		solution?: string;
		/** What the deal's offer is, once read: null with none. */
		current?: string | null;
		onchange?: () => void;
		onsent?: () => void;
	} = $props();

	const DAYS = 14;
	const blank = () => ({ what_we_do: solution, included: '', not_included: '', payment_terms: '', picture: '' });

	let loaded = $state(false);
	let offers = $state<Offer[]>([]);
	let form = $state(blank());
	let price = $state<number | null>(null);
	let days = $state<number | null>(DAYS);
	/** The draft as last saved, while the form still says the same. */
	let saved = $state<{ id: number; as: string } | null>(null);
	/** The person has opened the page of this very draft. */
	let seen = $state(false);
	let busy = $state(false);
	let note = $state('');
	let failure = $state('');
	/** The person was told it had been sent and wants to send it once more. */
	let again = $state(false);
	let way = $state('bale');
	let day = $state<string | null>(null);
	const ways = $derived(Object.entries(SALES.ways).map(([value, label]) => ({ value, label })));

	const ready = $derived(offers.find((o) => o.state === 'ready'));
	const closed = $derived(offers.find((o) => ['expired', 'withdrawn', 'blocked'].includes(o.state)));
	const rial = $derived(tomanToRial(price === null ? '' : String(price)));
	const echo = $derived(tomanEcho(price === null ? '' : String(price)));
	const whole = $derived(Boolean(form.what_we_do.trim() && form.included.trim() && rial && days && days >= 1 && days <= 60));
	const now = $derived(JSON.stringify([form, price, days]));
	const current = $derived(saved !== null && saved.as === now);
	const address = $derived(ready?.path ? new URL(ready.path, location.origin).href : '');

	$effect(() => {
		if (loaded) state_ = ready ? 'ready' : (closed?.state ?? (offers.length ? 'draft' : null));
	});

	// Read as the dialog opens: the step list asks whether an offer is ready.
	onMount(() => {
		day = dayIn(new Date(Date.now() + 3 * 86_400_000), tz);
		void run(load);
	});

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		offers = (await listOffers(opportunity))?.offers ?? [];
		const draft = offers.find((o) => o.state === 'draft');
		if (draft) {
			form = { what_we_do: draft.what_we_do, included: draft.included, not_included: draft.not_included, payment_terms: draft.payment_terms, picture: draft.picture };
			price = draft.price_rial / 10;
			days = draft.valid_days;
			saved = { id: draft.id, as: JSON.stringify([form, price, days]) };
		}
		loaded = true;
	}

	async function run(work: () => Promise<void>) {
		busy = true;
		failure = note = '';
		try {
			await work();
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	const refused = (code: string) => (failure = SALES.offer.refused[code] ?? SALES.offer.refusedOther);

	const save = () =>
		run(async () => {
			const as = now;
			const res = await saveOffer({ opportunity, ...form, price_rial: rial as number, valid_days: days as number });
			if ('refused' in res) return void refused(res.refused);
			saved = { id: res.id, as };
			seen = false;
		});

	const makeReady = () =>
		run(async () => {
			const res = await readyOffer((saved as { id: number }).id);
			if ('refused' in res) return void refused(res.refused);
			saved = null;
			await load();
			onchange();
		});

	const withdraw = (id: number) =>
		run(async () => {
			await withdrawOffer(id);
			await load();
			onchange();
		});

	const sent = (id: number) =>
		run(async () => {
			const res = await offerSent(id, way as ContactWay, toUtc({ day: day as string, hour: 9, minute: 0 }, tz), again);
			if (!('refused' in res)) return onsent();
			// Someone else recorded it or closed it meanwhile: show what is there now.
			again = false;
			await load();
			failure = SALES.offer.sentRefused[res.refused] ?? SALES.offer.sentRefusedOther;
		});

	async function copy() {
		try {
			await navigator.clipboard.writeText(address);
			note = SALES.copied;
		} catch {
			note = SALES.copyByHand;
		}
	}

	/** Enter in a one-line field must not save the deal and close the dialog. */
	const stay = (e: KeyboardEvent) => {
		if (e.key === 'Enter' && e.target instanceof HTMLInputElement) e.preventDefault();
	};
</script>

<details class="offer" data-testid="offer">
	<summary>{SALES.offer.title}</summary>
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="body" onkeydown={stay}>
		{#if !loaded}
			{#if failure}
				<ErrorPanel message={failure} onretry={() => run(load)} />
			{:else}
				<p class="note">{SALES.offer.loading}</p>
			{/if}
		{:else if ready}
			<p>{SALES.offer.open(jalaliDay(ready.valid_until ?? ''))}</p>
			{#if ready.interested_at}<p role="status"><strong>{SALES.offer.interested}</strong></p>{/if}
			{#if ready.sent_at}<p role="status" data-testid="sent">{SALES.offer.sent(jalaliDay(dayIn(new Date(ready.sent_at), tz)), ready.sent_by ?? SALES.none)}</p>{/if}
			{#if ready.sent_at && !again}
				<p>{SALES.offer.askAgain}</p>
				<div class="row">
					<Button onclick={() => (again = true)}>{SALES.offer.sendAgain}</Button>
					<Button loading={busy} onclick={() => void withdraw(ready.id)}>{SALES.offer.withdraw}</Button>
				</div>
			{:else}
				<p class="address" dir="ltr">{address}</p>
				<div class="row">
					<Button variant="primary" onclick={() => void copy()}>{SALES.offer.copy}</Button>
					<Button loading={busy} onclick={() => void withdraw(ready.id)}>{SALES.offer.withdraw}</Button>
					<span aria-live="polite">{note}</span>
				</div>
				<Select id="sales-offer-way" label={SALES.way} options={ways} bind:value={way} />
				<DatePicker id="sales-offer-follow" label={SALES.followUpDay} bind:value={day} />
				<div class="row">
					<Button loading={busy} disabled={!day} onclick={() => void sent(ready.id)}>{SALES.offer.iSent}</Button>
				</div>
			{/if}
		{:else}
			{#if closed}<p class="note">{closed.state === 'expired' ? SALES.offer.expired : closed.state === 'blocked' ? SALES.offer.blocked : SALES.offer.withdrawn}</p>{/if}
			{#each [['what_we_do', SALES.offer.whatWeDo, ''], ['included', SALES.offer.included, SALES.offer.perLine], ['not_included', SALES.offer.notIncluded, SALES.offer.perLine]] as const as [name, label, hint] (name)}
				<Field id="sales-offer-{name}" {label} {hint}>
					{#snippet control(c)}
						<textarea id={c.id} class="kit-input" rows="3" maxlength={2000} aria-describedby={c.describedby} bind:value={form[name]}></textarea>
					{/snippet}
				</Field>
			{/each}
			<NumberField id="sales-offer-price" label={SALES.offer.price} bind:value={price} min={1} steppers={false} />
			<p class="note" aria-live="polite">{echo ? CRM.paymentEcho(faDigits(echo)) : ''}</p>
			<TextField id="sales-offer-terms" label={SALES.offer.terms} bind:value={form.payment_terms} maxlength={500} />
			<NumberField id="sales-offer-days" label={SALES.offer.days} hint={SALES.offer.daysHint} bind:value={days} min={1} max={60} />
			<Image id="sales-offer-picture" label={SALES.offer.picture} field={{ type: 'string', maxLength: 200 }} bind:value={form.picture} />
			<div class="row">
				<Button loading={busy} disabled={!whole || current} onclick={() => void save()}>{SALES.offer.save}</Button>
				{#if current && saved}
					<a href={offerPreview(saved.id)} target="_blank" rel="noopener" onclick={() => (seen = true)}>{SALES.offer.preview}</a>
				{/if}
			</div>
			<div class="row">
				<Button variant="primary" loading={busy} disabled={!current || !seen} onclick={() => void makeReady()}>{SALES.offer.ready}</Button>
				<span class="note">{SALES.offer.readyHint}</span>
			</div>
		{/if}
		{#if loaded && failure}<p class="error" role="alert">{failure}</p>{/if}
	</div>
</details>

<style>
	summary {
		min-block-size: var(--size-touch);
		display: list-item;
		align-content: center;
		cursor: pointer;
		font-weight: 600;
	}
	.body {
		display: grid;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.body p {
		margin: 0;
	}
	textarea {
		inline-size: 100%;
		min-inline-size: 0;
		resize: vertical;
	}
	.address {
		overflow-wrap: anywhere;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-stack);
	}
	.row a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	.note {
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
