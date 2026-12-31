/**
 * The dashboard's view renderers, one per view type (UI primitives stage
 * 6b-1): the component, what its read answers, and how the answer becomes
 * the component's props. The types are the view Definitions'
 * (`GET /v1/views`); a vitest keeps the two lists equal.
 */
import type { Component } from 'svelte';
import type { ViewNode } from '$lib/api/views';
import { BarChart, DataTable, DonutChart, LineChart, StatCard } from '$lib/components/data';
import { EntityForm, ListDetail } from '$lib/components/patterns';
import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
import { dataTable, recordView, viewHead, entityForm, layout, listDetail, plain, report, type Props, type ReadAnswer } from './adapters';
import StatusList from './StatusList.svelte';
import FollowStatus from './FollowStatus.svelte';
import ViewFootnote from './ViewFootnote.svelte';
import ViewGrid from './ViewGrid.svelte';
import LazyPiece from './LazyPiece.svelte';
import ViewHead from './ViewHead.svelte';
import ViewAction from './ViewAction.svelte';
import ViewTable from './ViewTable.svelte';
import ViewRecord from './ViewRecord.svelte';
import ViewSection from './ViewSection.svelte';
import WalletFigures from './WalletFigures.svelte';
import ViewStack from './ViewStack.svelte';
import ViewTabs from './ViewTabs.svelte';

export interface ViewRenderer {
	component: Component<any>;
	/** What its read answers: one item, the loaders of a records read, or none (literal props). */
	takes: 'item' | 'records' | 'none';
	/** Holds other views; with a `bind`, repeats its one child per item. */
	container?: boolean;
	/** A container given no place for children when its node has none: an empty one would be drawn. */
	slotless?: boolean;
	/** Drawn instead when the node holds actions (`view-action`). */
	acting?: Component<any>;
	adapt(node: ViewNode, read: ReadAnswer): Props | null;
}

/** A whole piece: a page's own drawing under one name. */
const piece = (load: () => Promise<{ default: Component }>): ViewRenderer => ({ component: LazyPiece, takes: 'none', adapt: () => ({ load }) });

export const VIEWS: Record<string, ViewRenderer> = {
	'stat-card': { component: StatCard, takes: 'item', adapt: plain },
	'report-panel': { component: ReportPanel, takes: 'item', adapt: report },
	'list-detail': { component: ListDetail, takes: 'records', adapt: listDetail },
	'entity-form': { component: EntityForm, takes: 'records', adapt: entityForm },
	'data-table': { component: DataTable, acting: ViewTable, takes: 'records', adapt: dataTable },
	'line-chart': { component: LineChart, takes: 'item', adapt: plain },
	'bar-chart': { component: BarChart, takes: 'item', adapt: plain },
	'donut-chart': { component: DonutChart, takes: 'item', adapt: plain },
	'view-stack': { component: ViewStack, takes: 'none', container: true, adapt: layout },
	'view-grid': { component: ViewGrid, takes: 'none', container: true, adapt: layout },
	// The operator home's blocks (#804): one list component, a view type per read.
	'inbox-list': { component: StatusList, takes: 'item', adapt: plain },
	'host-list': { component: StatusList, takes: 'item', adapt: plain },
	'request-list': { component: StatusList, takes: 'item', adapt: plain },
	'wallet-figures': { component: WalletFigures, takes: 'item', adapt: plain },
	'view-section': { component: ViewSection, takes: 'none', container: true, adapt: layout },
	// The frame of an area's pages: the row of links over them, the note under them.
	'view-tabs': { component: ViewTabs, takes: 'none', adapt: plain },
	'follow-status': { component: FollowStatus, takes: 'item', container: true, adapt: plain },
	'view-footnote': { component: ViewFootnote, takes: 'none', adapt: plain },
	// The head of a page and its buttons; a table's rows hold `view-action` too.
	'view-head': { component: ViewHead, takes: 'records', container: true, slotless: true, adapt: viewHead },
	'view-action': { component: ViewAction, takes: 'none', adapt: plain },
	'record-view': { component: ViewRecord, takes: 'records', adapt: recordView },
	'shop-orders': piece(() => import('./ShopOrders.svelte')),
	'modules-list': piece(() => import('./ModulesList.svelte')),
	'crm-queue': piece(() => import('./CrmQueue.svelte')),
	'content-week': piece(() => import('./ContentWeek.svelte')),
	'appointments-day': piece(() => import('./AppointmentsDay.svelte')),
	'crm-pipeline': piece(() => import('./CrmPipeline.svelte')),
	'charges-setup': piece(() => import('./ChargesSetup.svelte')),
	'crm-import': piece(() => import('./CrmImport.svelte')),
	'daftar-query': piece(() => import('./DaftarQuery.svelte')),
	'daftar-tables': piece(() => import('./DaftarTables.svelte')),
	'translation-editor': piece(() => import('./TranslationEditor.svelte')),
	'outbox-cards': piece(() => import('./OutboxCards.svelte')),
	'guide-lessons': piece(() => import('./GuideLessons.svelte'))
};
