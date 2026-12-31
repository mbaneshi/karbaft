<script lang="ts">
	import { base as appBase } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { getSettings, putSettings } from '$lib/api/settings';
	import { ErrorPanel, Link, Skeleton, Toggle } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { LANGUAGES as T } from '$lib/messages/languages';

	/**
	 * The site's languages: the main one, shown only, and a switch for each
	 * other language the site may be offered in. It reads and saves the
	 * `languages` settings group as it is; the server checks the value.
	 *
	 * A whole piece: the heading is the document's (`lib/screens/languages.json`).
	 */
	let { read = getSettings, save = putSettings }: { read?: typeof getSettings; save?: typeof putSettings } = $props();

	/** The languages offered to every site, in the order shown. */
	const OFFERED = ['fa', 'ar', 'en'];

	let main = $state('fa');
	let enabled = $state<string[]>([]);
	/** A language the site already has on that is not offered above: it gets a switch too, and no save drops it. */
	let extra = $state<string[]>([]);
	let version = $state(0);
	let loaded = $state(false);
	let loadError = $state('');
	let error = $state('');
	let notice = $state('');
	let busy = $state(false);
	/** Bumped on every load: a switch keeps its own state, so after a save that failed it is drawn anew from what is stored. */
	let drawn = $state(0);

	const listed = $derived([...OFFERED, ...extra]);
	const others = $derived(listed.filter((l) => l !== main));

	async function load() {
		loadError = '';
		try {
			const s = await read('languages');
			main = typeof s.value.base === 'string' ? s.value.base : 'fa';
			enabled = Array.isArray(s.value.enabled) ? (s.value.enabled as string[]) : [];
			extra = enabled.filter((l) => !OFFERED.includes(l));
			version = s.version;
			drawn += 1;
			loaded = true;
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		load();
	});

	async function flip(lang: string, on: boolean) {
		busy = true;
		error = '';
		notice = '';
		// In the order shown, whatever order they were switched on in.
		const next = listed.filter((l) => l !== main && (l === lang ? on : enabled.includes(l)));
		try {
			const saved = await save('languages', { base: main, enabled: next }, version);
			enabled = next;
			version = saved.version;
			notice = T.switched(T.names[lang] ?? lang, on);
		} catch (e) {
			error = e instanceof Problem && e.status === 409 ? T.conflict : `${T.failed} ${e instanceof Problem ? problemMessage(e) : NETWORK_ERROR}`;
			await load();
		} finally {
			busy = false;
		}
	}
</script>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p class="notice" role="status">{notice}</p>{/if}

{#if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !loaded}
	<Skeleton lines={3} />
{:else}
	<section class="card" aria-labelledby="main-language">
		<h2 id="main-language">{T.base}</h2>
		<p class="value" data-testid="main-language">{T.names[main] ?? main}</p>
		<p class="muted">{T.baseHint}</p>
	</section>

	<section aria-labelledby="other-languages">
		<h2 id="other-languages">{T.others}</h2>
		<ul class="languages">
			{#each others as l (l)}
				<li class="card">
					{#key drawn}
						<Toggle id="language-{l}" label={T.names[l] ?? l} checked={enabled.includes(l)} disabled={busy} onchange={(v) => flip(l, v)} />
					{/key}
					{#if T.about[l]}<p class="muted">{T.about[l]}</p>{/if}
				</li>
			{/each}
		</ul>
		<p class="muted">{T.offHint}</p>
		{#if enabled.length > 0}
			<p><Link href="{appBase}/translations">{T.toTranslations}</Link></p>
		{/if}
	</section>
{/if}

<style>
	h2 {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-lg);
	}
	section {
		margin-block-end: calc(var(--space-gap-stack) * 2);
	}
	.languages {
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.value {
		margin: 0;
		font-weight: 700;
	}
	.muted {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
