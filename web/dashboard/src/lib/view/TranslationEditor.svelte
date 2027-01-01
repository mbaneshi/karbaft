<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { listEntities } from '$lib/api/entities';
	import { getSettings } from '$lib/api/settings';
	import { setTranslation, SITE_TEXTS, translationView, type TranslationView } from '$lib/api/translations';
	import { Badge, Button, EmptyState, ErrorPanel, Link, Skeleton, Tabs, Toggle, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { TRANSLATIONS as T } from '$lib/messages/translations';
	import { changes, dirOf, editable, pathLabel, progress } from '$lib/translations';

	/** A whole piece: the page's own drawing, moved here. */
	let {
		settings = getSettings,
		entities = listEntities,
		read = translationView,
		send = setTranslation
	}: { settings?: typeof getSettings; entities?: typeof listEntities; read?: typeof translationView; send?: typeof setTranslation } = $props();

	type Target = { key: string; type: string; id: string; label: string };

	let languages = $state<string[]>([]);
	let lang = $state('');
	let targets = $state<Target[]>([]);
	let target = $state<Target | null>(null);
	let view = $state<TranslationView | null>(null);
	/** What `view` and the drafts are of. A save goes there, whatever is chosen by then. */
	let of: { target: Target; lang: string } | null = null;
	/** Counts the reads: only the latest one's answer is written. */
	let asked = 0;
	let drafts = $state<Record<string, string>>({});
	let publishedDraft = $state(false);
	let loaded = $state(false);
	let loadError = $state('');
	let error = $state('');
	let notice = $state('');
	let busy = $state(false);

	function message(e: unknown): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		const code = Object.values(e.error_codes ?? {}).find((c) => c in T.errors);
		return (code && T.errors[code]) || problemMessage(e);
	}

	async function init() {
		loadError = '';
		try {
			const s = await settings('languages');
			languages = ((s.value.enabled as string[] | undefined) ?? []).filter((l) => l === 'ar' || l === 'en');
			lang = languages[0] ?? '';
			const pages = await entities('page', { limit: 100 });
			const posts = await entities('post', { limit: 100 });
			targets = [
				{ key: SITE_TEXTS.siteName.id, ...SITE_TEXTS.siteName, label: T.siteName },
				{ key: SITE_TEXTS.chrome.id, ...SITE_TEXTS.chrome, label: T.chrome },
				...pages.items.map((p) => ({
					key: `page:${p.id}`,
					type: 'page',
					id: p.id,
					label: T.page(String(p.data.title ?? p.data.slug ?? ''))
				})),
				...posts.items.map((p) => ({
					key: `post:${p.id}`,
					type: 'post',
					id: p.id,
					label: T.post(String(p.data.title ?? p.data.slug ?? ''))
				}))
			];
			target = targets[0];
			loaded = true;
		} catch (e) {
			loadError = message(e);
		}
	}

	async function open() {
		const mine = ++asked;
		if (!target || !lang) return;
		const want = { target, lang };
		error = '';
		notice = '';
		view = null;
		of = null;
		try {
			const v = await read(want.lang, want.target.type, want.target.id);
			if (mine !== asked) return;
			of = want;
			view = v;
			drafts = Object.fromEntries(editable(v.fields).map((r) => [r.path, r.text ?? '']));
			publishedDraft = v.published;
		} catch (e) {
			if (mine === asked) error = message(e);
		}
	}

	$effect(() => {
		init();
	});
	$effect(() => {
		void lang;
		void target;
		open();
	});

	async function save() {
		if (!of || !view) return;
		const saved = of;
		busy = true;
		error = '';
		notice = '';
		try {
			await send({
				target_type: saved.target.type,
				target_id: saved.target.id,
				lang: saved.lang,
				fields: changes(view.fields, drafts),
				published: publishedDraft
			});
			// Somewhere else by now: what is open there stays, and this is said by name.
			if (of !== saved) toasts.show(`${saved.target.label}: ${T.saved}`, 'success');
			else {
				await open();
				// After the reading, which clears the line; and only if nothing else was chosen meanwhile.
				if (target === saved.target && lang === saved.lang) notice = T.saved;
			}
		} catch (e) {
			if (of !== saved) toasts.show(`${saved.target.label}: ${message(e)}`, 'danger', 0);
			else error = message(e);
		} finally {
			busy = false;
		}
	}

	const langName: Record<string, string> = { ar: 'العربية', en: 'English' };
	const pr = $derived(view ? progress(view.fields) : { done: 0, total: 0 });
	const orphans = $derived(view ? view.fields.filter((r) => r.state === 'orphan').length : 0);
</script>

{#if loadError}
	<ErrorPanel message={loadError} onretry={init} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else if languages.length === 0}
	<div data-testid="no-language">
		<EmptyState title={T.noLanguage} text={T.noLanguageText} icon="globe">
			{#snippet action()}<Link href="{base}/languages">{T.toLanguages}</Link>{/snippet}
		</EmptyState>
	</div>
{:else}
	<Tabs label={T.languages} items={languages.map((l) => ({ value: l, label: langName[l] ?? l }))} bind:value={lang}>
		{#snippet panel()}
			<div class="layout">
				<nav class="targets" aria-label={T.targets}>
					{#each targets as t (t.key)}
						<button type="button" class="target" aria-current={target?.key === t.key} onclick={() => (target = t)}>{t.label}</button>
					{/each}
				</nav>
				<section class="editor">
					{#if error}<p class="error" role="alert">{error}</p>{/if}
					{#if notice}<p class="notice" role="status">{notice}</p>{/if}
					{#if !view}
						<Skeleton lines={3} />
					{:else if editable(view.fields).length === 0}
						<EmptyState title={T.empty} icon="check-circle" />
					{:else}
						<p class="progress" data-testid="progress">{T.progress(pr.done, pr.total)}</p>
						<ul class="rows">
							{#each editable(view.fields) as r (r.path)}
								<li class="row">
									<div class="head">
										<span class="name">{pathLabel(r.path, T.fields)}</span>
										<Badge tone={r.state === 'done' ? 'success' : r.state === 'stale' ? 'warning' : 'neutral'}>{T.states[r.state]}</Badge>
									</div>
									<div class="pair">
										<div class="base" dir="rtl" aria-label={T.base}>{r.base}</div>
										<textarea
											aria-label={`${T.translation}: ${pathLabel(r.path, T.fields)}`}
											dir={dirOf(lang)}
											rows={Math.min(8, Math.max(2, Math.ceil((r.base ?? '').length / 50)))}
											bind:value={drafts[r.path]}
										></textarea>
									</div>
								</li>
							{/each}
						</ul>
						{#if orphans > 0}<p class="muted" data-testid="orphans">{T.orphans(orphans)}</p>{/if}
						<div class="actions">
							<Toggle id="tr-published" label={T.published} bind:checked={publishedDraft} />
							<Button variant="primary" loading={busy} onclick={save}>{T.save}</Button>
						</div>
						<p class="muted">{T.publishHint}</p>
					{/if}
				</section>
			</div>
		{/snippet}
	</Tabs>
{/if}

<style>
	.layout {
		display: grid;
		grid-template-columns: minmax(10rem, 16rem) 1fr;
		gap: var(--space-gap-stack);
		align-items: start;
	}
	@media (max-width: 40rem) {
		.layout {
			grid-template-columns: 1fr;
		}
	}
	.targets {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}
	.target {
		text-align: start;
		padding: 0.5rem 0.75rem;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		background: none;
		color: inherit;
		font: inherit;
		cursor: pointer;
	}
	.target[aria-current='true'] {
		background: var(--color-surface-raised);
		border-color: var(--color-border-default);
		font-weight: 600;
	}
	.rows {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-gap-stack);
	}
	.row {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		align-items: center;
		justify-content: space-between;
		margin-block-end: 0.5rem;
		font-size: var(--font-size-sm);
	}
	.name {
		color: var(--color-text-muted);
	}
	.pair {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: var(--space-gap-inline);
	}
	@media (max-width: 40rem) {
		.pair {
			grid-template-columns: 1fr;
		}
	}
	.base {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		padding: 0.5rem;
		background: var(--color-surface-sunken, transparent);
		border-radius: var(--radius-control);
	}
	textarea {
		font: inherit;
		padding: 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-base, transparent);
		color: inherit;
		min-inline-size: 0;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-stack);
		margin-block: var(--space-gap-stack) 0.5rem;
	}
	.progress,
	.muted {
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
