<script lang="ts">
	import { onDestroy } from 'svelte';
	import { page } from '$app/state';
	import { getSettings, putSettings, schema, themeRevisions } from '$lib/api/settings';
	import { siteOverview } from '$lib/api/overview';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, ErrorPanel, PageHeader, Skeleton, toasts } from '$lib/components';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import { KIT } from '$lib/messages/kit';
	import { SETTINGS } from '$lib/messages/settings';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import DocHistory from '$lib/DocHistory.svelte';
	import { settingsValue } from '$lib/entityPayload';
	import type { Errors, Group, Revision } from '$lib/types';
	import { siteInfo } from '$lib/api/site';
	import ThemePreview from '../ThemePreview.svelte';
	import HeaderPreview from '../HeaderPreview.svelte';
	import OfficialBotNotice from '../OfficialBotNotice.svelte';
	import BriefChannel from '../BriefChannel.svelte';
	import { labelsOf } from '../preview';
	import { SCREEN_LESSONS } from '$lib/lessons';
	import { LessonLinks } from '$lib/components/patterns';
	import { NOTIFY_SHOP_GUIDE } from '$lib/messages/guides';
	import { withoutBaleChat } from '../notify';
	import { shopInfo } from '../../shop/data';

	let group = $state<Group | null>(null);
	let value = $state<Record<string, unknown>>({});
	let version = $state(0);
	/** The values as last loaded or saved, to tell unsaved edits. */
	let savedJson = $state('');
	const dirty = $derived(savedJson !== '' && JSON.stringify(value) !== savedJson);
	let errorCodes = $state<Errors>({});
	let failure = $state('');
	let loadFailure = $state('');
	let conflict = $state(false);
	let busy = $state(false);
	let loading = $state(true);
	let reloadKey = $state(0);
	let history = $state<Revision[]>([]);
	let restored = $state(false);

	/** This page's group, for good: another one gets a page of its own (`OwnPage`, in the root layout). */
	const name = page.params.group ?? '';
	/** Left for another page: what became of the save is said by the group's name. */
	let left = false;
	onDestroy(() => (left = true));
	$effect(() => {
		void reloadKey;
		group = null;
		loading = true;
		failure = loadFailure = '';
		conflict = false;
		errorCodes = {};
		history = [];
		restored = false;
		// Left for another group: a slow answer for this one must not stand in its place.
		let live = true;
		(async () => {
			try {
				const [s, got] = await Promise.all([schema(), getSettings(name)]);
				if (!live) return;
				const found = s.groups.find((g) => g.group === name) ?? null;
				value = found ? settingsValue(found.schema, got.value) : got.value;
				group = found;
				version = got.version;
				savedJson = JSON.stringify(value);
				if (!group) loadFailure = SETTINGS.notFound;
				if (name === 'theme') {
					try {
						const found = await themeRevisions();
						if (live) history = found;
					} catch {
						// Older history is useful but must not hide the working form.
						if (live) history = [];
					}
				}
			} catch (e) {
				if (live) loadFailure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			} finally {
				if (live) loading = false;
			}
		})();
		return () => (live = false);
	});

	async function save(v: Record<string, unknown>) {
		if (!group) return;
		busy = true;
		failure = '';
		conflict = false;
		errorCodes = {};
		try {
			const res = await putSettings(group.group, v, version);
			version = res.version;
			savedJson = JSON.stringify(v);
			restored = false;
			toasts.show(left ? `${group.label}: ${SETTINGS.saved}` : SETTINGS.saved, 'success');
		} catch (e) {
			if (left) toasts.show(`${group.label}: ${ENTITIES.notSaved} ${e instanceof Problem ? problemMessage(e) : NETWORK_ERROR}`, 'danger', 0);
			if (!(e instanceof Problem)) failure = NETWORK_ERROR;
			else {
				if (e.status === 422) errorCodes = e.error_codes ?? {};
				conflict = e.status === 409;
				const root = errorCodes[''];
				failure = root
					? fieldMessage(root)
					: e.status === 422
						? SETTINGS.fixErrors
						: conflict
							? SETTINGS.conflict
							: problemMessage(e);
			}
		} finally {
			busy = false;
		}
	}

	function restore(data: Record<string, unknown>) {
		if (!group) return;
		// Settings contain nested objects and arrays; do not let an unsaved
		// draft mutate the history item held by the page.
		value = settingsValue(group.schema, structuredClone(data));
		restored = true;
	}

	// With a shop on, what people come to this page for is the word of a new order.
	let shop = $state(false);
	$effect(() => {
		if (group?.group !== 'notify') return;
		shopInfo().then(
			(s) => (shop = s !== null),
			() => (shop = false)
		);
	});

	const isTheme = $derived(group?.group === 'theme');
	const isSite = $derived(group?.group === 'site');

	// Notifications (note 37): without the site's own Bale bot, a link code
	// from here goes nowhere; say where alerts come from, and keep the rest of
	// the form (the SMS mobile) with the Bale chat field left out.
	let ownBot = $state<boolean | null>(null);
	$effect(() => {
		if (group?.group !== 'notify' || ownBot !== null) return;
		siteInfo().then(
			(i) => (ownBot = i.bale_bot === true),
			() => (ownBot = true)
		);
	});
	// The morning brief goes by one channel, which the server picks: say which.
	let brief = $state<{ channel: 'bale' | 'sms' | 'none'; ownBot: boolean } | null>(null);
	$effect(() => {
		if (group?.group !== 'brief') {
			brief = null;
			return;
		}
		siteOverview().then(
			(o) => (brief = o.brief_channel ? { channel: o.brief_channel, ownBot: o.services.bale.own_bot } : null),
			() => (brief = null)
		);
	});
	const official = $derived(group?.group === 'notify' && ownBot === false && !value.bale_chat_id);
	const waiting = $derived(group?.group === 'notify' && ownBot === null);
	const screenLessons = $derived(group && group.group in SCREEN_LESSONS ? SCREEN_LESSONS[group.group as keyof typeof SCREEN_LESSONS] : []);
	const labels = $derived(labelsOf(group?.schema.properties));
	const formSchema = $derived(group && official ? withoutBaleChat(group.schema) : group?.schema);
</script>

{#snippet lessonActions()}
	<LessonLinks ids={screenLessons} />
{/snippet}

{#if group}
	<PageHeader title={group.label} description={group.group === 'notify' && shop ? SETTINGS.notifyShop : SETTINGS.description[group.group]} guideText={group.group === 'notify' && shop ? NOTIFY_SHOP_GUIDE : undefined} actions={screenLessons.length ? lessonActions : undefined} />
	{#if official}
		<div class="notice"><OfficialBotNotice /></div>
	{/if}
	{#if group.group === 'brief' && brief}
		<BriefChannel {...brief} />
	{/if}
	{#if waiting}
		<div class="loading" role="status" aria-busy="true">
			<span class="kit-visually-hidden">{KIT.loading}</span>
			<Skeleton lines={2} height="var(--size-touch)" />
		</div>
	{:else}
		<div class="screen" class:with-preview={isTheme || isSite} class:theme={isTheme}>
			<div class="form">
				{#if restored}<p class="notice" role="status">{ENTITIES.restoredNotice}</p>{/if}
				{#if failure}
					<div class="failure" role="alert">
						<p>{failure}</p>
						{#if conflict}<Button onclick={() => void reloadKey++}>{SETTINGS.reload}</Button>{/if}
					</div>
				{/if}
				<SchemaForm schema={formSchema ?? group.schema} bind:value {errorCodes} {busy} onsubmit={save} />
				{#if isTheme}
					<DocHistory
						kind="settings:theme"
						id="theme"
						head={version}
						{dirty}
						onreverted={() => void reloadKey++}
						older={{ revisions: history, onrestore: restore }}
					/>
				{/if}
			</div>
			{#if isTheme}
				<div class="side">
					<ThemePreview {value} {labels} onsuggest={(f, c) => (value[f] = c)} />
				</div>
			{:else if isSite}
				<div class="side">
					<HeaderPreview {value} />
				</div>
			{/if}
		</div>
	{/if}
{:else if loadFailure}
	<ErrorPanel message={loadFailure} onretry={() => void reloadKey++} />
{:else if loading}
	<div class="loading" role="status" aria-busy="true">
		<span class="kit-visually-hidden">{KIT.loading}</span>
		<Skeleton lines={4} height="var(--size-touch)" />
	</div>
{/if}

<style>
	.notice {
		margin-block-end: var(--space-gap-section);
	}
	.screen {
		display: grid;
		gap: var(--space-gap-section);
		max-inline-size: var(--size-measure-form);
	}
	.screen.with-preview {
		max-inline-size: none;
	}
	@media (min-width: 64rem) {
		.screen.with-preview {
			grid-template-columns: minmax(18rem, 26rem) minmax(0, 1fr);
			align-items: start;
		}
		.side {
			position: sticky;
			inset-block-start: calc(var(--size-topbar) + var(--space-gap-stack));
		}
	}
	/* Narrow screens, theme: the preview leads and stays in view while choosing (note 33). */
	@media (max-width: 63.99rem) {
		.screen.theme .side {
			order: -1;
			position: sticky;
			inset-block-start: var(--size-topbar);
			z-index: 1;
			padding-block: var(--space-gap-inline);
			background: var(--color-surface-page);
			border-block-end: 1px solid var(--color-border-default);
		}
	}
	.form,
	.side {
		min-inline-size: 0;
	}
	.failure {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-radius: var(--radius-card);
		color: var(--color-state-danger);
	}
	.failure p {
		margin: 0;
	}
	.loading {
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: var(--size-measure-form);
	}
</style>
