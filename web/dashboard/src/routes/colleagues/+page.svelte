<script lang="ts">
	import { onMount, tick } from 'svelte';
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
	import { Badge, Button, Checkbox, Dialog, ErrorLine, LoadState, Ltr, PageHeader, Select, TextField, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { COLLEAGUES as T } from '$lib/messages/colleagues';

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
		adding = true;
	}

	async function add(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		errors = {};
		try {
			const made = await addColleague({ username, phone, role });
			adding = false;
			showLink(made.token);
			await load();
		} catch (err) {
			const codes = err instanceof Problem ? (err.error_codes ?? {}) : {};
			const found = Object.entries(codes).map(([k, code]) => [k.slice(1), T.refusals[code] ?? T.refusals.other]);
			if (found.length) errors = Object.fromEntries(found);
			else toasts.show(say(err), 'danger', 0);
		} finally {
			busy = false;
		}
	}

	/** The pressed button is disabled and may be replaced: the focus goes back to the person's row. */
	async function keepRow(id: string) {
		await tick();
		if (!document.activeElement || document.activeElement === document.body)
			document.querySelector<HTMLElement>(`li[data-person="${CSS.escape(id)}"]`)?.focus();
	}

	async function act(run: () => Promise<unknown>, done: string) {
		busy = true;
		try {
			await run();
			if (done) toasts.show(done, 'success');
			await load();
			return true;
		} catch (e) {
			toasts.show(say(e), 'danger', 0);
			return false;
		} finally {
			busy = false;
		}
	}

	/** The focus is back on the pressed button before the dialog opens, so closing it returns there. */
	async function giveLink(p: Colleague, button: HTMLElement) {
		let token = '';
		if (!(await act(async () => (token = (await newSignInLink(p.id)).token), ''))) return;
		await tick();
		button.focus();
		showLink(token);
	}

	async function turnOn(p: Colleague) {
		await act(() => switchOn(p.id), T.switchedOn);
		await keepRow(p.id);
	}

	function startRole(p: Colleague) {
		changing = p;
		nextRole = p.role in T.roles ? p.role : 'secretary';
		roleOpen = true;
	}

	async function saveRole() {
		const p = changing;
		if (p && (await act(() => setRole(p.id, nextRole), T.saved))) roleOpen = false;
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
			busy = false;
			await keepRow(p.id);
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

<LoadState value={people} error={failed ? T.loadFailed : ''} onretry={load} isEmpty={() => false} lines={3}>
	{#snippet children(people)}
	<ul class="people">
		{#each people as p (p.id)}
			<li class="person" data-testid="person" data-person={p.id} tabindex="-1">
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
							<Button variant="quiet" disabled={busy} onclick={(e) => giveLink(p, e.currentTarget as HTMLElement)}>{T.newLink}</Button>
							<Button variant="danger" disabled={busy} onclick={() => startOff(p)}>{T.switchOff}</Button>
						{:else}
							<Button disabled={busy} onclick={() => turnOn(p)}>{T.switchOn}</Button>
						{/if}
					</div>
				{/if}
			</li>
		{/each}
	</ul>
	{/snippet}
</LoadState>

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
	</form>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (adding = false)}>{T.cancel}</Button>
		<Button type="submit" form="add-colleague" variant="primary" loading={busy}>{T.create}</Button>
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
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (roleOpen = false)}>{T.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={saveRole}>{T.save}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={offOpen} title={T.offTitle(leaving?.username ?? '')} description={T.offText}>
	{#if leaving && !alerts}
		<LoadState value={alerts} error={offError} onretry={() => startOff(leaving!)} small />
	{:else if alerts && leaving}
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
	{#if alerts}<ErrorLine message={offError} />{/if}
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
	.person:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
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
</style>
