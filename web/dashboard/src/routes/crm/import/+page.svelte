<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity } from '$lib/api/entities';
	import { Badge, Button, Checkbox, ErrorPanel, FilePicker, LoadState, Ltr, PageHeader } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { crmInfo, listAll } from '../data';
	import { businessData, classify, contactData, CSV_COLUMNS, keysOf, readImport, summarize, type CsvRow, type Verdict } from '../logic';
	import { CRM } from '../messages';

	/**
	 * CSV import of businesses (and an optional contact per row). The file is
	 * read in the browser and previewed with the duplicate rule applied; the
	 * preview is the dry run. Importing creates each row through the normal
	 * create commands, so every row is audited. Nothing is ever merged.
	 */
	let off = $state(false);
	let failure = $state('');
	let fileError = $state('');
	let checking = $state(false);
	let rows = $state<CsvRow[]>([]);
	let verdicts = $state<Verdict[]>([]);
	/** Possible duplicates a person chose to import anyway, by row index. */
	let anyway = $state<Record<number, boolean>>({});
	let withOpportunity = $state(true);
	let running = $state(false);
	let done = $state(0);
	let imported = $state<number | null>(null);
	let errors = $state<string[]>([]);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const counts = $derived(summarize(verdicts));
	const chosen = $derived(verdicts.map((v, i) => v.kind === 'new' || (v.kind === 'possible' && !!anyway[i])));
	const toImport = $derived(chosen.filter(Boolean).length);

	$effect(() => {
		crmInfo().then(
			(i) => (off = !i),
			(e) => (failure = message(e))
		);
	});

	async function pick(file: File | null) {
		fileError = '';
		rows = [];
		verdicts = [];
		anyway = {};
		imported = null;
		errors = [];
		if (!file) return;
		const parsed = readImport(await file.text());
		if (!parsed.ok) {
			fileError = parsed.error === 'empty' ? CRM.emptyFile : `${CRM.badHeader} ${CSV_COLUMNS.join(', ')}`;
			return;
		}
		checking = true;
		try {
			const existing = (await listAll('crm_business')).items.map((b) => keysOf(b.data));
			rows = parsed.rows;
			verdicts = classify(parsed.rows, existing);
		} catch (err) {
			fileError = message(err);
		} finally {
			checking = false;
		}
	}

	async function run() {
		running = true;
		done = 0;
		errors = [];
		let n = 0;
		for (const [i, r] of rows.entries()) {
			if (!chosen[i]) continue;
			const row = faDigits(i + 1);
			try {
				const { id } = await createEntity('crm_business', businessData(r));
				n++;
				const contact = contactData(r);
				if (contact) {
					try {
						await createEntity('crm_contact', { business: id, ...contact });
					} catch (err) {
						errors.push(`${CRM.contactFailed(row)} ${message(err)}`);
					}
				}
				if (withOpportunity) await createEntity('crm_opportunity', { business: id, title: r.name });
			} catch (err) {
				errors.push(`${CRM.rowFailed(row)} ${message(err)}`);
			}
			done++;
		}
		imported = n;
		running = false;
	}

	function verdictText(v: Verdict): string {
		if (v.kind === 'certain') return CRM.certainOf(v.of);
		if (v.kind === 'invalid') return CRM.noName;
		return '';
	}
</script>

<PageHeader title={CRM.importTitle} description={CRM.importIntro} />

{#if off}
	<p class="note">{CRM.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={() => location.reload()} />
{:else}
	<Write>
	<div class="file">
		<FilePicker id="crm-file" label={CRM.file} accept=".csv,text/csv" hint={CRM.fileHint} error={fileError || undefined} disabled={running} onpick={pick} />
	</div>

	{#if checking}
		<p class="note">{CRM.checking}</p>
		<LoadState value={null} />
	{:else if verdicts.length}
		<dl class="counts" data-testid="import-counts">
			{#each Object.entries(CRM.counts) as [k, label] (k)}
				<div><dt>{label}</dt><dd data-count={k}>{faDigits(counts[k as keyof typeof counts])}</dd></div>
			{/each}
		</dl>

		<div class="table-wrap">
			<table data-testid="import-preview">
				<thead>
					<tr><th>{CRM.colRow}</th><th>{CRM.colName}</th><th>{CRM.colCity}</th><th>{CRM.colPhone}</th><th>{CRM.colVerdict}</th></tr>
				</thead>
				<tbody>
					{#each rows as r, i (i)}
						{@const v = verdicts[i]}
						<tr data-kind={v.kind}>
							<td>{faDigits(i + 1)}</td>
							<td>{r.name}</td>
							<td>{r.city}</td>
							<td>{#if r.phone}<Ltr text={r.phone} />{/if}</td>
							<td>
								{#if v.kind === 'new'}
									<Badge tone="success">{CRM.counts.new}</Badge>
								{:else if v.kind === 'possible'}
									<Badge tone="warning">{CRM.counts.possible}</Badge>
									<span class="why">{CRM.possibleOf}</span>
									<ul class="why">
										{#each v.matches as m (m.of)}<li>«{m.of}»: {m.reasons.map((x) => CRM.reasons[x]).join('، ')}</li>{/each}
									</ul>
									<Checkbox id="crm-anyway-{i}" label={CRM.importAnyway} checked={!!anyway[i]} onchange={(on) => (anyway[i] = on)} disabled={running} />
								{:else}
									<Badge tone={v.kind === 'certain' ? 'neutral' : 'danger'}>{CRM.counts[v.kind]}</Badge>
									<span class="why">{verdictText(v)}</span>
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>

		<div class="run">
			<Checkbox id="crm-with-opp" label={CRM.makeOpportunity} bind:checked={withOpportunity} disabled={running} />
			<Button variant="primary" loading={running} disabled={!toImport || running || imported !== null} onclick={run}>
				{CRM.runImport(faDigits(toImport))}
			</Button>
			{#if running}<span class="note" aria-live="polite">{CRM.importing(faDigits(done), faDigits(toImport))}</span>{/if}
		</div>
		{#if imported !== null}
			<p class="done" role="status">{CRM.imported(faDigits(imported))} <a href="{base}/crm">{CRM.pipeline}</a></p>
		{/if}
		{#if errors.length}
			<ul class="error" role="alert">{#each errors as e, i (i)}<li>{e}</li>{/each}</ul>
		{/if}
	{/if}
	</Write>
{/if}

<style>
	.note,
	.why {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.file {
		max-inline-size: 32rem;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
	.counts {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack);
		margin: 0 0 var(--space-gap-stack);
	}
	.counts div {
		padding: 0.5rem 0.9rem;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.counts dt {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.counts dd {
		margin: 0;
		font-size: var(--font-size-lg);
		font-weight: 600;
	}
	.table-wrap {
		overflow-x: auto;
		margin-block-end: var(--space-gap-stack);
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
	}
	th,
	td {
		padding: 0.5rem 0.6rem;
		text-align: start;
		vertical-align: top;
		border-block-end: 1px solid var(--color-border-default);
	}
	th {
		color: var(--color-text-muted);
		font-weight: 600;
	}
	td {
		overflow-wrap: anywhere;
	}
	/* On a phone each row of the file stands as a block, so no column is off to the side. */
	@media (max-width: 40rem) {
		thead {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
		table,
		tbody,
		tr,
		td {
			display: block;
		}
		tr {
			padding-block: 0.5rem;
			border-block-end: 1px solid var(--color-border-default);
		}
		td {
			padding: 0.1rem 0;
			border: 0;
		}
	}
	ul.why {
		margin: 0.25rem 0;
		padding-inline-start: 1.1rem;
	}
	.run {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-stack);
	}
</style>
