/**
 * The dashboard's view renderers, one per view type (UI primitives stage
 * 6b-1): the component, what its read answers, and how the answer becomes
 * the component's props. The types are the view Definitions'
 * (`GET /v1/views`); a vitest keeps the two lists equal.
 */
import type { Component } from 'svelte';
import type { ViewNode } from '$lib/api/views';
import { dataTable, recordView, viewHead, entityForm, layout, listDetail, plain, report, type Props, type ReadAnswer } from './adapters';
import StatusList from './StatusList.svelte';
import FollowStatus from './FollowStatus.svelte';
import ViewFootnote from './ViewFootnote.svelte';
import ViewGrid from './ViewGrid.svelte';
import ViewHead from './ViewHead.svelte';
import ViewAction from './ViewAction.svelte';
import { bring, type Later } from './LazyView.svelte';
import ViewRange from './ViewRange.svelte';
import ViewSection from './ViewSection.svelte';
import ViewStack from './ViewStack.svelte';
import ViewTabs from './ViewTabs.svelte';

export interface ViewRenderer {
	/** Drawn at once: the small parts a page has around what it shows. */
	component?: Component<any>;
	/** Or asked for when a document names the view, so that no page carries what it does not draw. */
	load?: Later;
	/** What its read answers: one item, the loaders of a records read, or none (literal props). */
	takes: 'item' | 'records' | 'none';
	/** Holds other views; with a `bind`, repeats its one child per item. */
	container?: boolean;
	/** A container given no place for children when its node has none: an empty one would be drawn. */
	slotless?: boolean;
	/** Holds the head's buttons until it says its own part has arrived (`ScreenState.held`). */
	holds?: boolean;
	/** Loaded and drawn instead when the node holds actions (`view-action`). */
	acting?: Later;
	adapt(node: ViewNode, read: ReadAnswer): Props | null;
}

export const VIEWS: Record<string, ViewRenderer> = {
	'stat-card': { load: () => import('$lib/components/data/StatCard.svelte'), takes: 'item', adapt: plain },
	'report-panel': { load: () => import('$lib/components/patterns/ReportPanel.svelte'), takes: 'item', adapt: report },
	'list-detail': { load: () => import('$lib/components/patterns/ListDetail.svelte'), takes: 'records', adapt: listDetail },
	'entity-form': { load: () => import('$lib/components/patterns/EntityForm.svelte'), takes: 'records', adapt: entityForm },
	'data-table': { load: () => import('$lib/components/data/DataTable.svelte'), acting: () => import('./ViewTable.svelte'), takes: 'records', adapt: dataTable },
	'line-chart': { load: () => import('$lib/components/data/LineChart.svelte'), takes: 'item', adapt: plain },
	'bar-chart': { load: () => import('$lib/components/data/BarChart.svelte'), takes: 'item', adapt: plain },
	'donut-chart': { load: () => import('$lib/components/data/DonutChart.svelte'), takes: 'item', adapt: plain },
	'view-stack': { component: ViewStack, takes: 'none', container: true, adapt: layout },
	'view-grid': { component: ViewGrid, takes: 'none', container: true, adapt: layout },
	// The operator home's blocks (#804): one list component, a view type per read.
	'inbox-list': { component: StatusList, takes: 'item', adapt: plain },
	'host-list': { component: StatusList, takes: 'item', adapt: plain },
	'request-list': { component: StatusList, takes: 'item', adapt: plain },
	'wallet-figures': { load: () => import('./WalletFigures.svelte'), takes: 'item', adapt: plain },
	'view-section': { component: ViewSection, takes: 'none', container: true, adapt: layout },
	// The frame of an area's pages: the row of links over them, their date range, the note under them.
	'view-tabs': { component: ViewTabs, takes: 'none', adapt: plain },
	'view-range': { component: ViewRange, takes: 'none', adapt: plain },
	'view-map': { load: () => import('./ViewMap.svelte'), takes: 'item', adapt: report },
	'follow-status': { component: FollowStatus, takes: 'item', container: true, adapt: plain },
	'view-footnote': { component: ViewFootnote, takes: 'none', adapt: plain },
	// The head of a page and its buttons; a table's rows hold `view-action` too.
	'view-head': { component: ViewHead, takes: 'records', container: true, slotless: true, adapt: viewHead },
	'view-action': { component: ViewAction, takes: 'none', adapt: plain },
	'record-view': { load: () => import('./ViewRecord.svelte'), takes: 'records', adapt: recordView },
	'shop-orders': { load: () => import('./ShopOrders.svelte'), takes: 'none', adapt: () => ({}) },
	'files-grid': { load: () => import('./FilesGrid.svelte'), takes: 'none', holds: true, adapt: () => ({}) },
	'shop-products': { load: () => import('./ShopProducts.svelte'), takes: 'none', holds: true, adapt: plain },
	'modules-list': { load: () => import('./ModulesList.svelte'), takes: 'none', adapt: () => ({}) },
	'crm-queue': { load: () => import('./CrmQueue.svelte'), takes: 'none', adapt: () => ({}) },
	'content-week': { load: () => import('./ContentWeek.svelte'), takes: 'none', holds: true, adapt: () => ({}) },
	'appointments-day': { load: () => import('./AppointmentsDay.svelte'), takes: 'none', adapt: () => ({}) },
	'crm-pipeline': { load: () => import('./CrmPipeline.svelte'), takes: 'none', adapt: () => ({}) },
	'charges-setup': { load: () => import('./ChargesSetup.svelte'), takes: 'none', adapt: () => ({}) },
	'crm-import': { load: () => import('./CrmImport.svelte'), takes: 'none', adapt: () => ({}) },
	'daftar-query': { load: () => import('./DaftarQuery.svelte'), takes: 'none', adapt: () => ({}) },
	'daftar-tables': { load: () => import('./DaftarTables.svelte'), takes: 'none', adapt: () => ({}) },
	'translation-editor': { load: () => import('./TranslationEditor.svelte'), takes: 'none', adapt: () => ({}) },
	'outbox-cards': { load: () => import('./OutboxCards.svelte'), takes: 'none', adapt: () => ({}) },
	'guide-lessons': { load: () => import('./GuideLessons.svelte'), takes: 'none', adapt: () => ({}) },
	'closing-form': { load: () => import('./ClosingForm.svelte'), takes: 'none', adapt: () => ({}) },
	'wallet-topup': { load: () => import('./WalletTopup.svelte'), takes: 'none', adapt: () => ({}) },
	'access-key-form': { load: () => import('./AccessKeyForm.svelte'), takes: 'none', adapt: () => ({}) },
	'language-switches': { load: () => import('./LanguageSwitches.svelte'), takes: 'none', adapt: () => ({}) },
	'usage-figures': { load: () => import('./UsageFigures.svelte'), takes: 'none', adapt: () => ({}) },
	'end-users-list': { load: () => import('./EndUsersList.svelte'), takes: 'none', adapt: () => ({}) },
	'sales-board': { load: () => import('./SalesBoard.svelte'), takes: 'none', adapt: () => ({}) },
	'colleague-list': { load: () => import('./ColleagueList.svelte'), takes: 'none', adapt: () => ({}) },
	'booking-switches': { load: () => import('./BookingSwitches.svelte'), takes: 'none', adapt: () => ({}) },
	'client-notice': { load: () => import('./ClientNotice.svelte'), takes: 'none', adapt: () => ({}) },
	'site-fleet': { load: () => import('./SiteFleet.svelte'), takes: 'none', adapt: () => ({}) },
	'site-requests': { load: () => import('./SiteRequests.svelte'), takes: 'none', adapt: () => ({}) },
	'plans-board': { load: () => import('./PlansBoard.svelte'), takes: 'none', holds: true, adapt: () => ({}) },
	'studio-list': { load: () => import('./StudioList.svelte'), takes: 'none', holds: true, adapt: () => ({}) }
};

/** Every view's code at once: for a test that looks right after drawing. A page asks only for what it names. */
export const warmViews = () => Promise.all(Object.values(VIEWS).flatMap((r) => [r.load, r.acting].filter((l) => !!l).map((l) => bring(l))));
