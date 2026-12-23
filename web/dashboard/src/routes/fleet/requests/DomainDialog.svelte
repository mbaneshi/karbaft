<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { checkCertificate, checkDomain, setSiteDomain, type DomainCheck, type SiteRequest } from '$lib/api/fleet';
	import { Button, Dialog, Ltr, TextField } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { REQUESTS } from '$lib/messages/fleet';

	let { id, data, onchange }: { id: string; data: SiteRequest; onchange: () => void } = $props();

	const COPY = REQUESTS.domain;
	let open = $state(false);
	let name = $state('');
	/** What the records of one name looked like when asked; gone once the name is edited. */
	let checked = $state<DomainCheck | null>(null);
	let error = $state('');
	let busy = $state('');

	const host = $derived(name.trim().toLowerCase());
	const shown = $derived(checked?.host === host ? checked : null);

	async function run(what: string, job: () => Promise<void>) {
		busy = what;
		error = '';
		try {
			await job();
		} catch (e) {
			if (e instanceof Problem) {
				const code = Object.values(e.error_codes ?? {})[0] as string | undefined;
				error = what === 'check' && e.status === 422 ? COPY.badName : (COPY.codes[code ?? ''] ?? problemMessage(e));
			} else error = NETWORK_ERROR;
		} finally {
			busy = '';
		}
	}

	const check = (e: SubmitEvent) => {
		e.preventDefault();
		run('check', async () => {
			checked = await checkDomain(id, host);
		});
	};
	const change = (what: string, job: () => Promise<unknown>) =>
		run(what, async () => {
			await job();
			open = false;
			onchange();
		});
</script>

<Button onclick={() => (open = true)}>{COPY.open}</Button>
<Dialog bind:open title={COPY.open} description={data.domain ? undefined : COPY.intro}>
	{#if data.domain}
		<p><Ltr text={data.domain} /> — {COPY.certificate[data.certificate ?? 'waiting']}</p>
		{#if data.certificate === 'failed'}
			<p>{COPY.certificateFailed}</p>
			<Button loading={busy === 'again'} onclick={() => change('again', () => checkCertificate(id))}>{COPY.checkAgain}</Button>
		{/if}
		<Button loading={busy === 'back'} onclick={() => change('back', () => setSiteDomain(id, null))}>{COPY.back}</Button>
	{:else}
		{#if data.domain_error}
			<!-- After a failure the server may have moved the site anyway. -->
			<Button loading={busy === 'back'} onclick={() => change('back', () => setSiteDomain(id, null))}>{COPY.backOwn}</Button>
		{/if}
		<form onsubmit={check}>
			<TextField id="domain-{id}" label={COPY.name} hint={COPY.nameHint} bind:value={name} dir="ltr" />
			<Button type="submit" loading={busy === 'check'} disabled={!host}>{COPY.check}</Button>
		</form>
		{#if shown}
			{#if shown.address}
				<table>
					<thead>
						<tr><th>{COPY.cols.name}</th><th>{COPY.cols.type}</th><th>{COPY.cols.value}</th><th>{COPY.cols.now}</th></tr>
					</thead>
					<tbody>
						{#each shown.records as record (record.name)}
							<tr>
								<td><Ltr text={record.name} /></td>
								<td>A</td>
								<td><Ltr text={shown.address} /></td>
								<td>
									{#if !(record.cdn && record.state === 'elsewhere')}{COPY.recordStates[record.state]}{/if}
									{#if record.state !== 'ok' && record.found.length}<Ltr text={record.found.join(', ')} />{/if}
									{#if record.cdn}<p>{COPY.cdn(record.cdn)}</p>{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
				<p role="status">{shown.ready ? COPY.ready : COPY.waitingRecords}</p>
			{:else}
				<p role="status">{COPY.noAddress}</p>
			{/if}
		{/if}
		<Button variant="primary" loading={busy === 'connect'} disabled={!shown?.ready} onclick={() => change('connect', () => setSiteDomain(id, host))}>{COPY.connect}</Button>
	{/if}
	{#if error}<p role="alert">{error}</p>{/if}
</Dialog>

<style>
	form {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		margin-block-end: var(--space-gap-stack);
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
	}
	th,
	td {
		text-align: start;
		vertical-align: top;
		padding: var(--space-2);
		border-block-end: 1px solid var(--color-border);
	}
</style>
