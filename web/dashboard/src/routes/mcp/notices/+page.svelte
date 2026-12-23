<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { addNotice, NOTICE_EVENTS, notices, removeNotice, testNotice, type Delivery, type Notice } from '$lib/api/notices';
	import { Badge, Button, Checkbox, EmptyState, ErrorPanel, Ltr, PageHeader, Skeleton, TextField } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { MCP } from '$lib/messages/mcp';
	import { NOTICE_ERRORS, NOTICES } from '$lib/messages/notices';
	import { problemMessage } from '$lib/messages';

	/**
	 * The addresses the site tells when a request arrives (#459): add one,
	 * see how its last notice ended, send a test, switch it off. The signing
	 * secret is shown once, here, and is kept only in this page's memory.
	 */
	let list = $state<Notice[]>([]);
	let loaded = $state(false);
	let loadError = $state('');
	let error = $state('');
	let notice = $state('');

	let url = $state('');
	let chosen = $state<Record<string, boolean>>({});
	let adding = $state(false);
	let fresh = $state<{ id: string; url: string; secret: string } | null>(null);
	let copyNote = $state('');

	let testing = $state<string | null>(null);
	let asking = $state<string | null>(null);
	let removing = $state<string | null>(null);

	const picked = $derived(NOTICE_EVENTS.filter((e) => chosen[e]));
	const onItsWay = $derived(list.some((n) => n.last?.state === 'queued' && n.last.tries === 0));

	function message(e: unknown): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		if (e.code === 'module.disabled') return MCP.off;
		for (const code of Object.values(e.error_codes ?? {})) {
			if (NOTICE_ERRORS[code]) return NOTICE_ERRORS[code];
		}
		return problemMessage(e);
	}

	async function load() {
		loadError = '';
		try {
			list = (await notices()).notices;
			loaded = true;
		} catch (e) {
			loadError = message(e);
		}
	}

	$effect(() => {
		load();
	});

	// A notice that has not been tried yet is looked at again shortly.
	$effect(() => {
		if (!onItsWay) return;
		const again = setInterval(load, 3000);
		return () => clearInterval(again);
	});

	async function add(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		notice = '';
		if (picked.length === 0) {
			error = NOTICES.pick;
			return;
		}
		adding = true;
		try {
			const address = url.trim();
			const made = await addNotice(address, [...picked]);
			fresh = { ...made, url: address };
			copyNote = '';
			url = '';
			chosen = {};
			await load();
		} catch (err) {
			error = message(err);
		} finally {
			adding = false;
		}
	}

	async function copy(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			copyNote = NOTICES.copied;
		} catch {
			copyNote = NOTICES.copyFailed;
		}
	}

	async function test(id: string) {
		testing = id;
		error = '';
		notice = '';
		try {
			notice = (await testNotice(id)).queued ? NOTICES.testQueued : NOTICES.testWaiting;
			await load();
		} catch (err) {
			error = message(err);
		} finally {
			testing = null;
		}
	}

	async function remove(id: string) {
		removing = id;
		error = '';
		notice = '';
		try {
			await removeNotice(id);
			list = list.filter((n) => n.id !== id);
			if (fresh?.id === id) fresh = null;
			notice = NOTICES.offDone;
		} catch (err) {
			error = message(err);
		} finally {
			removing = null;
			asking = null;
		}
	}

	const label = (event: string) => (NOTICES.events as Record<string, string>)[event] ?? event;

	function result(d: Delivery): { text: string; tone: 'success' | 'danger' | 'warning' | 'info' } {
		if (d.state === 'sent') return { text: NOTICES.sent, tone: 'success' };
		if (d.state === 'failed') return { text: NOTICES.failed, tone: 'danger' };
		return d.tries > 0 ? { text: NOTICES.retrying, tone: 'warning' } : { text: NOTICES.waiting, tone: 'info' };
	}
</script>

<PageHeader title={NOTICES.title} description={NOTICES.intro} />

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p class="notice" role="status">{notice}</p>{/if}

{#if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else}
	{#if fresh}
		<section class="card fresh" aria-labelledby="notice-fresh" data-testid="fresh">
			<h2 id="notice-fresh">{NOTICES.secretTitle}</h2>
			<p class="warn">{NOTICES.secretOnce}</p>
			<dl>
				<div>
					<dt>{NOTICES.url}</dt>
					<dd><span class="long"><Ltr code text={fresh.url} /></span></dd>
				</div>
				<div>
					<dt>{NOTICES.secret}</dt>
					<dd>
						<span class="long" data-testid="fresh-secret"><Ltr code text={fresh.secret} /></span>
						<Button variant="quiet" icon="copy" onclick={() => fresh && copy(fresh.secret)}>{NOTICES.copy}</Button>
					</dd>
				</div>
			</dl>
			{#if copyNote}<p class="muted" role="status">{copyNote}</p>{/if}
			<Button variant="primary" onclick={() => (fresh = null)}>{NOTICES.done}</Button>
		</section>
	{/if}

	<section class="card" aria-labelledby="notice-new">
		<h2 id="notice-new">{NOTICES.newTitle}</h2>
		<form onsubmit={add}>
			<TextField id="notice-url" label={NOTICES.url} hint={NOTICES.urlHint} bind:value={url} required maxlength={500} dir="ltr" />
			<fieldset>
				<legend>{NOTICES.eventsTitle}</legend>
				{#each NOTICE_EVENTS as event (event)}
					<Checkbox
						id="notice-{event.replace('.', '-')}"
						label={label(event)}
						checked={chosen[event] === true}
						onchange={(on) => (chosen = { ...chosen, [event]: on })}
					/>
				{/each}
			</fieldset>
			<Button type="submit" variant="primary" icon="plus" loading={adding}>{NOTICES.add}</Button>
		</form>
	</section>

	<section aria-labelledby="notice-list">
		<h2 id="notice-list">{NOTICES.listTitle}</h2>
		{#if list.length === 0}
			<div data-testid="empty"><EmptyState title={NOTICES.empty} text={NOTICES.emptyText} /></div>
		{:else}
			<ul class="list">
				{#each list as n (n.id)}
					<li class="card">
						<div class="long head"><Ltr code text={n.url} /></div>
						<div class="row">
							{#each n.events as e (e)}<Badge>{label(e)}</Badge>{/each}
						</div>
						<div class="row" data-testid="last">
							<span class="muted">{NOTICES.last}</span>
							{#if n.last}
								<span>{label(n.last.event)}، {jalali(n.last.at)}</span>
								<Badge tone={result(n.last).tone}>{result(n.last).text}</Badge>
							{:else}
								<span>{NOTICES.none}</span>
							{/if}
						</div>
						{#if n.off}
							<div class="row" data-testid="off">
								<Badge tone="danger">{NOTICES.stopped}</Badge>
								<span>{NOTICES.why[n.off]}</span>
							</div>
						{/if}
						{#if n.failed}<p class="muted">{NOTICES.lost}: {n.failed.toLocaleString('fa-IR')}</p>{/if}
						{#if asking === n.id}
							<div class="row">
								<span>{NOTICES.offSure}</span>
								<Button variant="danger" loading={removing === n.id} onclick={() => remove(n.id)}>{NOTICES.offYes}</Button>
								<Button variant="quiet" disabled={removing === n.id} onclick={() => (asking = null)}>{NOTICES.cancel}</Button>
							</div>
						{:else}
							<div class="row">
								{#if !n.off}
									<Button loading={testing === n.id} disabled={testing !== null} onclick={() => test(n.id)}>{NOTICES.test}</Button>
								{/if}
								<Button variant="quiet" disabled={removing !== null} onclick={() => (asking = n.id)}>{n.off ? NOTICES.drop : NOTICES.off}</Button>
							</div>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	section {
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-lg);
	}
	.card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.fresh {
		border-color: var(--color-state-warning);
	}
	form {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-stack);
		inline-size: 100%;
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		font-weight: 600;
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.head {
		font-weight: 600;
	}
	.long {
		overflow-wrap: anywhere;
		min-inline-size: 0;
		max-inline-size: 100%;
	}
	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
		font-size: var(--font-size-sm);
		inline-size: 100%;
	}
	dl div {
		display: contents;
	}
	dt {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.warn {
		margin: 0;
		font-weight: 600;
	}
	.muted {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		color: var(--color-state-success);
	}
</style>
