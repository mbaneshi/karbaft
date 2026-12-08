<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { outboxFailures, retryOutbox, type OutboxFailure } from '$lib/api/outbox';
	import { jalali } from '$lib/jalali';
	import { OUTBOX, OUTBOX_RETRY_ERRORS } from '$lib/messages/outbox';
	import { problemMessage } from '$lib/messages';

	let items = $state<OutboxFailure[]>([]);
	let total = $state(0);
	let loaded = $state(false);
	let error = $state('');
	let notice = $state('');
	let busy = $state<string | null>(null);

	function message(e: unknown): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		const root = e.error_codes?.[''];
		return (root && OUTBOX_RETRY_ERRORS[root]) || problemMessage(e);
	}

	async function load() {
		try {
			const r = await outboxFailures();
			items = r.items;
			total = r.total;
			loaded = true;
		} catch (e) {
			error = message(e);
		}
	}

	$effect(() => {
		load();
	});

	async function retry(id: string) {
		busy = id;
		error = '';
		notice = '';
		try {
			await retryOutbox(id);
			notice = OUTBOX.retried;
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
	}
</script>

<h1>{OUTBOX.title}</h1>
<p>{OUTBOX.intro}</p>

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p role="status">{notice}</p>{/if}

{#if loaded}
	{#if items.length === 0}
		<p data-testid="empty">{OUTBOX.empty}</p>
	{:else}
		<p data-testid="total">{OUTBOX.total(total)}</p>
		<section class="card">
			<table>
				<thead>
					<tr>
						<th>{OUTBOX.channel}</th>
						<th>{OUTBOX.recipient}</th>
						<th>{OUTBOX.created}</th>
						<th>{OUTBOX.failed}</th>
						<th>{OUTBOX.attempts}</th>
						<th>{OUTBOX.error}</th>
						<th></th>
					</tr>
				</thead>
				<tbody>
					{#each items as f (f.id)}
						<tr>
							<td>{OUTBOX.channels[f.channel] ?? f.channel}</td>
							<td dir="ltr">{f.recipient}</td>
							<td>{jalali(f.created_at)}</td>
							<td>{jalali(f.failed_at)}</td>
							<td>{f.attempts.toLocaleString('fa-IR')}</td>
							<td dir="ltr"><small>{f.error ?? ''}</small></td>
							<td>
								{#if f.retryable}
									<button type="button" disabled={busy !== null} onclick={() => retry(f.id)}>{OUTBOX.retry}</button>
								{:else}
									<small>{OUTBOX.expired}</small>
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</section>
	{/if}
{/if}
