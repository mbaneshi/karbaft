<script lang="ts">
	import { onMount } from 'svelte';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import {
		addColleague,
		alertsOf,
		colleagues,
		newSignInLink,
		OWNER_ROLE,
		setRole,
		switchOff,
		switchOn,
		type Alerts,
		type Colleague
	} from '$lib/api/colleagues';
	import { Badge, Button, Checkbox, Dialog, ErrorPanel, Ltr, PageHeader, Select, Skeleton, TextField, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { COLLEAGUES as T } from '$lib/messages/colleagues';
	import { proofOf } from '$lib/api/proof';
	import ProofFields from '$lib/components/ProofFields.svelte';

	/** The dashboard's users: add, hand over the one-time link, choose the role, switch off and on. */
	const roleIds = ['secretary', 'orders', 'writer', OWNER_ROLE];
	const options = roleIds.map((value) => ({ value, label: T.roles[value].label }));
	const roleLabel = (role: string) => T.roles[role]?.label ?? role;

	let people = $state<Colleague[] | null>(null);
	let failed = $state(false);
	let myName = $state('');
	let busy = $state(false);

	let adding = $state(false);
	let username = $state('');
	let phone = $state('');
	/** The default is the secretary, never the owner. */
	let role = $state('secretary');
	let errors = $state<Record<string, string>>({});

	/** Shown once the server has asked: the open dialog gives management rights. */
	let asks = $state(false);
	let password = $state('');
	let proofCode = $state('');

	function forgetProof() {
		asks = false;
		password = proofCode = '';
	}

	/** A refusal stays until the act it refused goes through. */
	let refused = 0;
	function refuse(e: unknown) {
		toasts.dismiss(refused);
		refused = toasts.show(say(e), 'danger', 0);
	}

	const proofAsked = (e: unknown) => e instanceof Problem && e.code === 'auth.proof_required';

	let linkOpen = $state(false);
	let link = $state('');

	let changing = $state<Colleague | null>(null);
	let roleOpen = $state(false);
	let nextRole = $state('secretary');

	let leaving = $state<Colleague | null>(null);
	let offOpen = $state(false);
	let alerts = $state<Alerts | null>(null);
	let change = $state(false);
	let smsNew = $state('');
	let stopBale = $state(false);
	let offError = $state('');

	const say = (e: unknown) =>
		e instanceof Problem ? (Object.values(e.errors ?? {})[0] && fieldMessage(e)) || problemMessage(e) : NETWORK_ERROR;

	/** The refusals this screen can meet, in the reader's language. */
	function fieldMessage(e: Problem): string | undefined {
		const code = Object.values(e.error_codes ?? {})[0];
		return code ? T.refusals[code] : undefined;
	}

	async function load() {
		failed = false;
		try {
			people = await colleagues();
		} catch {
			failed = true;
		}
	}

	onMount(() => {
		me()
			.then((u) => (myName = u.username))
			.catch(() => {});
		void load();
	});

	function showLink(token: string) {
		link = `${location.origin}${base}/setup?token=${encodeURIComponent(token)}`;
		linkOpen = true;
	}

	function startAdding() {
		username = '';
		phone = '';
		role = 'secretary';
		errors = {};
		forgetProof();
		adding = true;
	}

	async function add(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		errors = {};
		try {
			const made = await addColleague({ username, phone, role, ...proofOf(password, proofCode) });
			forgetProof();
			toasts.dismiss(refused);
			adding = false;
			showLink(made.token);
			await load();
		} catch (err) {
			if (proofAsked(err)) {
				asks = true;
				return;
			}
			const codes = err instanceof Problem ? (err.error_codes ?? {}) : {};
			const found = Object.entries(codes).map(([k, code]) => [k.slice(1), T.refusals[code] ?? T.refusals.other]);
			if (found.length) errors = Object.fromEntries(found);
			else refuse(err);
		} finally {
			busy = false;
		}
	}

	/** A button's act the server asked a proof for, waiting in its dialog. */
	let waiting = $state<{ title: string; run: () => Promise<unknown>; done: string } | null>(null);
	let waitingOpen = $state(false);

	async function guarded(title: string, run: () => Promise<unknown>, done: string) {
		busy = true;
		try {
			await run();
			waitingOpen = false;
			forgetProof();
			toasts.dismiss(refused);
			if (done) toasts.show(done, 'success');
			await load();
		} catch (e) {
			if (proofAsked(e)) {
				waiting = { title, run, done };
				waitingOpen = true;
			} else refuse(e);
		} finally {
			busy = false;
		}
	}

	function giveLink(p: Colleague) {
		forgetProof();
		void guarded(T.newLink, async () => showLink((await newSignInLink(p.id, proofOf(password, proofCode))).token), '');
	}

	function giveBack(p: Colleague) {
		forgetProof();
		void guarded(T.switchOn, () => switchOn(p.id, proofOf(password, proofCode)), T.switchedOn);
	}

	function startRole(p: Colleague) {
		changing = p;
		nextRole = p.role in T.roles ? p.role : 'secretary';
		forgetProof();
		roleOpen = true;
	}

	async function saveRole() {
		const p = changing;
		if (!p) return;
		busy = true;
		try {
			await setRole(p.id, nextRole, proofOf(password, proofCode));
			forgetProof();
			toasts.dismiss(refused);
			roleOpen = false;
			toasts.show(T.saved, 'success');
			await load();
		} catch (e) {
			if (proofAsked(e)) asks = true;
			else refuse(e);
		} finally {
			busy = false;
		}
	}

	async function startOff(p: Colleague) {
		leaving = p;
		alerts = null;
		change = false;
		stopBale = false;
		offError = '';
		offOpen = true;
		try {
			const now = await alertsOf(p.id);
			alerts = now;
			smsNew = now.theirs_sms ? '' : (now.sms_phone ?? '');
		} catch (e) {
			offError = say(e);
		}
	}

	async function confirmOff() {
		const p = leaving;
		if (!p || !alerts) return;
		busy = true;
		offError = '';
		try {
			await switchOff(p.id, change ? { sms_phone: smsNew, stop_bale: stopBale } : null);
			offOpen = false;
			toasts.show(T.switchedOff, 'success');
			await load();
		} catch (e) {
			offError = say(e);
		} finally {
			busy = false;
		}
	}

	async function copy() {
		try {
			await navigator.clipboard.writeText(link);
			toasts.show(T.copied, 'success');
		} catch {
			/* no clipboard: the link stays on screen to select by hand */
		}
	}
</script>

<PageHeader title={T.title} description={T.intro} />

<p><Button variant="primary" icon="plus" onclick={startAdding}>{T.add}</Button></p>

{#if failed}
	<ErrorPanel message={T.loadFailed} onretry={load} />
{:else if !people}
	<Skeleton />
{:else}
	<ul class="people">
		{#each people as p (p.id)}
			<li class="person" data-testid="person">
				<div class="who">
					<strong><Ltr text={p.username} /></strong>
					<span class="role">{roleLabel(p.role)}</span>
					{#if p.username === myName}<Badge>{T.you}</Badge>{/if}
					{#if !p.active}<Badge tone="warning">{T.off}</Badge>{/if}
					{#if p.phone}<span class="phone"><Ltr text={p.phone} /></span>{/if}
				</div>
				{#if p.username !== myName}
					<div class="acts">
						{#if p.active}
							<Button variant="quiet" disabled={busy} onclick={() => startRole(p)}>{T.changeRole}</Button>
							<Button variant="quiet" disabled={busy} onclick={() => giveLink(p)}>{T.newLink}</Button>
							<Button variant="danger" disabled={busy} onclick={() => startOff(p)}>{T.switchOff}</Button>
						{:else}
							<Button disabled={busy} onclick={() => giveBack(p)}>{T.switchOn}</Button>
						{/if}
					</div>
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<dl class="roles">
	{#each roleIds as id (id)}
		<div class="card">
			<dt>{T.roles[id].label}</dt>
			<dd>{T.roles[id].says}</dd>
		</div>
	{/each}
</dl>

<Dialog bind:open={adding} title={T.add}>
	<form id="add-colleague" onsubmit={add}>
		<TextField id="colleague-name" label={T.name} hint={T.nameHint} error={errors.username} bind:value={username} autocomplete="off" required />
		<TextField id="colleague-phone" type="tel" label={T.phone} hint={T.phoneHint} error={errors.phone} bind:value={phone} dir="ltr" autocomplete="off" required />
		<Select id="colleague-role" label={T.role} {options} bind:value={role} hint={T.roles[role]?.says} error={errors.role} />
		{#if asks}<ProofFields id="add-proof" bind:password bind:code={proofCode} />{/if}
	</form>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (adding = false)}>{T.cancel}</Button>
		<Button type="submit" form="add-colleague" variant="primary" loading={busy}>{T.create}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={waitingOpen} title={waiting?.title ?? ''}>
	<ProofFields id="act-proof" bind:password bind:code={proofCode} />
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (waitingOpen = false)}>{T.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={() => waiting && guarded(waiting.title, waiting.run, waiting.done)}>{waiting?.title}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={linkOpen} title={T.linkTitle} description={T.linkText}>
	<p class="link" data-testid="link"><Ltr code text={link} /></p>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (linkOpen = false)}>{T.close}</Button>
		<Button variant="primary" icon="copy" onclick={copy}>{T.copy}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={roleOpen} title={T.changeRole}>
	<Select id="next-role" label={T.role} {options} bind:value={nextRole} hint={T.roles[nextRole]?.says} />
	{#if asks}<ProofFields id="role-proof" bind:password bind:code={proofCode} />{/if}
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (roleOpen = false)}>{T.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={saveRole}>{T.save}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={offOpen} title={T.offTitle(leaving?.username ?? '')} description={T.offText}>
	{#if alerts && leaving}
		<section class="alerts" data-testid="alerts">
			<h3>{T.alertsTitle}</h3>
			{#if !alerts.sms_phone && !alerts.bale}
				<p>{T.alertsNone}</p>
			{:else}
				<ul>
					{#if alerts.sms_phone}
						<li>{T.alertsSms} <Ltr text={alerts.sms_phone} /> {#if alerts.theirs_sms}<strong>{T.theirs(leaving.username)}</strong>{/if}</li>
					{/if}
					{#if alerts.bale}
						<li>{T.alertsBale} {#if alerts.theirs_bale}<strong>{T.theirs(leaving.username)}</strong>{/if}</li>
					{/if}
				</ul>
			{/if}
			<Checkbox id="change-alerts" label={T.changeAlerts} bind:checked={change} />
			{#if change}
				<TextField id="alert-phone" type="tel" label={T.smsNew} hint={T.smsNewHint} bind:value={smsNew} dir="ltr" autocomplete="off" />
				{#if alerts.bale}<Checkbox id="stop-bale" label={T.stopBale} bind:checked={stopBale} />{/if}
			{/if}
		</section>
	{/if}
	{#if offError}<p class="error" role="alert">{offError}</p>{/if}
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (offOpen = false)}>{T.cancel}</Button>
		<Button variant="danger" loading={busy} disabled={!alerts} onclick={confirmOff}>{T.offConfirm}</Button>
	{/snippet}
</Dialog>

<style>
	.people {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: var(--size-measure-wide);
	}
	.person,
	.card {
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		padding: var(--space-gap-stack);
	}
	.person {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack);
		align-items: center;
		justify-content: space-between;
	}
	.who,
	.acts {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		align-items: center;
	}
	.role,
	.phone,
	dd {
		color: var(--color-text-muted);
	}
	.roles {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
		gap: var(--space-gap-stack);
		max-inline-size: var(--size-measure-wide);
	}
	dt {
		font-weight: 700;
	}
	dd {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.link {
		overflow-wrap: anywhere;
	}
	.alerts h3 {
		font-size: var(--font-size-md);
	}
	.error {
		color: var(--color-danger);
	}
</style>
