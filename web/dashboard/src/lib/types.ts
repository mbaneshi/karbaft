import type { ViewNode } from '$lib/api/views';

export interface FieldSchema {
	type?: string | string[];
	items?: FieldSchema;
	$ref?: string;
	/** A trailing `null` is the «none» choice of an optional field. */
	enum?: (string | number | null)[];
	maxLength?: number;
	minLength?: number;
	pattern?: string;
	minimum?: number;
	maximum?: number;
	/** The server's value for a field a stored object lacks (serde's `#[serde(default)]`). */
	default?: unknown;
	'x-label'?: string;
	'x-widget'?: string;
	/** One plain line under the field saying what it changes. */
	'x-hint'?: string;
	/** Persian label per `enum` value, in the same order. */
	'x-labels'?: string[];
	/** Internal: kept and saved, never shown. */
	'x-hidden'?: boolean;
	/** Written by the system: takes no input, and an enum gets a list column. */
	readOnly?: boolean;
	/** Shown only while every named field holds the given value. */
	'x-show-when'?: Record<string, unknown>;
	/** The id of a row of this entity type (`x-ref`): a searchable picker, the title in lists. */
	'x-ref'?: string;
	anyOf?: FieldSchema[];
	/** On a `datetime` field: the site's IANA timezone (added by the server from config). */
	'x-timezone'?: string;
	/** A whole number in minor units of the site's currency (the record's own `currency` when it has one). */
	'x-money'?: boolean;
	/** On a `blocks` field: the block types the editor may add. */
	'x-blocks'?: BlockDef[];
	/** On a `blocks` field: block types a stored page may hold that nothing offers: kept, editable and removable, never added. */
	'x-blocks-kept'?: BlockDef[];
	/** On a `blocks` field: the purpose groups of `x-blocks`, in catalogue order. */
	'x-block-groups'?: { id: string; label: string }[];
	/** On a `blocks` field: the style keys a section and a page block take, each a choice of steps. */
	/** Style forms by node kind: the section's, a leaf block's, and one per container type (stage 5b). */
	'x-style'?: { section: ObjectSchema; block: ObjectSchema; [type: string]: ObjectSchema };
	/** On a `blocks` field: style keys a stored block may hold that are kept and can be removed, with no control to set them. */
	'x-style-kept'?: string[];
	/** On a `blocks` field: the public sources a block that reads may name (UI primitives stage 4a). */
	'x-sources'?: SourceInfo[];
	/** On a `blocks` field: the intake commands a form may run (UI primitives stage 4b). */
	'x-actions'?: ActionInfo[];
	/** An object field's own fields: the form shows them as a group. */
	properties?: Record<string, FieldSchema>;
	/** On an object field: its fields in form order. */
	'x-order'?: string[];
}

export interface BlockVariant {
	id: string;
	label: string;
	/** One plain Persian line on what it looks like. */
	hint?: string;
	description: string;
}

export interface BlockDef {
	/** A stored page may hold it and it can be edited, but it is not offered. */
	kept?: boolean;
	type: string;
	label: string;
	schema: ObjectSchema;
	/** Contract v2: layouts, the first is the default. */
	variants?: BlockVariant[];
	icon?: string;
	group?: string;
	/** One plain Persian line on what the block is for (the picker shows it). */
	hint?: string;
	/** English, for the agent. */
	description?: string;
	/** What the block reads (UI primitives stage 4a): its source and how its props make the default. */
	reads?: BlockReads;
	/** What the block runs when a visitor submits it (UI primitives stage 4b). */
	acts?: BlockActs;
	/** A container (UI primitives stage 5b): it holds page blocks. Absent on a leaf. */
	accepts?: 'page';
	/** A container's own style keys, after the block's. */
	style?: string[];
	/** A site's piece (UI primitives stage 5c): the version placed, its slots and its region. */
	version?: number;
	slots?: SlotDecl[];
	region?: 'page' | 'page_template';
	/** A piece's first fixture: the props a new instance starts with. */
	fixtures?: Record<string, unknown>[];
}

/** A named place in a piece where each use puts its own blocks. */
export interface SlotDecl {
	name: string;
	label: string;
	/** Block types a fill may hold; `['page']` means any page block. */
	accepts: string[];
	max: number;
}

/** An intake command a form may run, with its record's label. */
export interface ActionInfo {
	command: string;
	label: string;
}

export interface BlockActs {
	/** The prop naming the intake record (`target` on the form). */
	target_prop: string;
	/** The fields the block's template posts. */
	posts: string[];
	consent_variants: string[];
}

/** A public source a block may read: its filters and its maximum. */
export interface SourceInfo {
	name: string;
	label: string;
	filters: string[];
	max_limit: number;
}

export interface BlockReads {
	source: string;
	limit_prop: string | null;
	default_limit: number;
	where_props: [string, string][];
}

export interface ObjectSchema {
	type?: string;
	$defs?: Record<string, ObjectSchema>;
	required?: string[];
	properties?: Record<string, FieldSchema>;
	/** The visible fields in form order. */
	'x-order'?: string[];
	/** On an entity: its menu icon (`design/icons`), else a folder. */
	'x-icon'?: string;
	/** On an entity: its menu section id, else «محتوا». */
	'x-section'?: string;
	/** On an entity: `false` keeps it out of the menu (another screen shows it). */
	'x-menu'?: boolean;
	/** On an entity: its menu order (`MenuEntry.order`), else 20. */
	'x-menu-order'?: number;
	/** On an entity: listed under its section's «تنظیمات پیشرفته» fold. */
	'x-menu-advanced'?: boolean;
	/** On an entity: one plain Persian line on what it holds (Daftar). */
	'x-description'?: string;
}

export interface Group {
	group: string;
	label: string;
	schema: ObjectSchema;
}

export type Errors = Record<string, string>;

/**
 * A record Definition as `/v1/modules` serves it (`Definition::to_json` plus
 * `label_plural` and `title_field`). These fields are part of the served
 * contract; callers and mocks should provide the same complete definition.
 */
export interface RecordDefinition {
	kind: 'record';
	type: string;
	version: number;
	label: string;
	hint: string;
	description: string;
	icon?: string | null;
	group?: string | null;
	schema: ObjectSchema;
	label_plural: string;
	title_field: string;
	/** The assistant may propose changes to records of this type. Absent on older servers. */
	agent_proposes?: boolean;
}

export type EntityInfo = RecordDefinition;

export interface ModuleInfo {
	id: string;
	version: string;
	label: string;
	enabled: boolean;
	reason: string | null;
	entities: EntityInfo[];
	settings: Group[];
	/** Present while the feature is sold on this site and the site has no entitlement. */
	locked?: {
		feature: string;
		unit: string;
		trial_available: boolean;
		/** When the paid period ran out; absent for a module never bought or taken back. */
		ended_at?: string;
		/** The owner's rows stay open to read. */
		readable?: boolean;
	};
	/**
	 * Present while the feature is sold here and holds nothing a visitor could
	 * use. `path` is the screen its owner fills first; `null` when the panel
	 * has none and the operator loads the data.
	 */
	setup?: { path: string | null };
	/** The label of a locked feature this one shows; visitors do not see it meanwhile. */
	waits_for?: string;
	/** The end of the period the site holds now; absent when it has no end. */
	paid_until?: string;
	/** Present while the feature is held and its next period may be paid. */
	renewable?: { feature: string; unit: string; expires_at: string };
}

export interface EntityRow {
	id: string;
	version: number;
	data: Record<string, unknown>;
	updated_at?: string;
}

export interface Revision {
	at: string;
	/** The actor's `sub`. */
	actor: string;
	/** `human`, `agent`, `system` or `visitor`; absent on old servers. */
	actor_kind?: string | null;
	/** The person's username (the one who saved, or the one an agent acted for). */
	actor_name?: string | null;
	/** Bare verb: created / updated / deleted. */
	event: string;
	version: number;
	data: Record<string, unknown>;
}

export interface PageBlock {
	id: string;
	type: string;
	variant?: string;
	props: Record<string, unknown>;
}

export interface PageDoc {
	slug: string;
	title: string;
	published: boolean;
	doc: { sections: { id?: string; band?: string; spacing?: string; anchor?: string; blocks: PageBlock[] }[] };
}

export interface ChangesetChange {
	page_id: string;
	slug: string;
	base_version: number;
	before: PageDoc | null;
	after: PageDoc;
}

export interface ChangesetOp {
	command: string;
	input: Record<string, unknown>;
}

export interface ChangesetView {
	id: string;
	status: string;
	summary: string;
	ops?: ChangesetOp[];
	base?: unknown;
	proposed_by?: string;
	conversation_id?: string | null;
	created_at?: string;
	decided_at?: string | null;
	decided_by?: string | null;
	result?: unknown;
	changes: ChangesetChange[];
	/** Pieces it would save (UI primitives stage 5c-2), with their versions. */
	pieces?: { type: string; version: number; label: string }[];
	stale: boolean;
	/** An attached file had a part in it. */
	from_file?: boolean;
}

/** One line of `GET /v1/agent/conversations`; `updated_at` is the last message's time. */
export interface ConversationSummary {
	id: string;
	title: string;
	updated_at: string;
}

export interface ChatMessage {
	role: string;
	content: string;
	/** The file ids of the pictures a message was sent with. */
	pictures?: string[];
	/** The view a reply of the assistant carries (UI primitives stage 6b-3): its root node. */
	view?: ViewNode | null;
}

/** What a chat turn is about, checked by the server (`POST /v1/agent/chat`). */
export interface ChatContext {
	type: 'page';
	id: string;
}

export type DocumentNote = 'picture_pages' | 'picture_text' | 'headers_footers' | 'footnotes' | 'comments' | 'hidden_sheets' | 'hidden_rows';

/** One thing a running assistant turn did or is doing. Never holds text. */
export interface TurnStep {
	kind: 'model' | 'tool' | 'filing';
	/** A tool step's command (`read.page`, `page.set_block`), while the turn runs; else null. */
	tool: string | null;
	status: 'running' | 'done' | 'failed';
}

export interface TurnProgress {
	state: 'waiting' | 'working' | 'done' | 'failed' | 'stopped';
	steps: TurnStep[];
}

export interface ChatReply {
	conversation_id: string;
	reply: string;
	changeset_id: string | null;
	/** Records this turn proposed (a new product, a changed question); each waits in the inbox. */
	proposal_ids?: string[];
	/** The reply's view, when the turn asked for views and the assistant showed one. */
	view?: ViewNode | null;
	/** How much of an attached document the turn carried. */
	document?: {
		truncated: boolean;
		chars: number;
		pages_read: number | null;
		pages_total: number | null;
		/** What was left out, or read though the file hides it. */
		notes?: { kind: DocumentNote; count?: number }[];
	};
}

/** `GET /v1/wallet`: amounts are integer rials. */
export interface WalletStatus {
	mode: 'free' | 'prepaid';
	balance_rial: number;
	held_rial: number;
	available_rial: number;
	holds: { id: number; at: string; amount_rial: number; capability: string; expires_at: string }[];
	totals: { capability: string; spent_rial: number; quantity: number; uses: number }[];
	/** The operator's prices: shown read-only, never editable here. */
	prices: PriceList;
	prices_source: 'config' | 'operator' | 'default';
}

export interface PriceList {
	ai_hold_rial: number;
	min_charge_rial: number;
	ai_markup_percent: number;
	ai_models: { model: string; prompt_per_1k_rial: number; completion_per_1k_rial: number }[];
	units: { capability: string; unit: string; rial_per_unit: number }[];
}

/** One row of `GET /v1/wallet/ledger`. */
export interface LedgerEntry {
	id: number;
	at: string;
	kind: 'topup' | 'hold' | 'capture' | 'release' | 'adjust';
	amount_rial: number;
	capability: string | null;
	provider: string | null;
	unit: string | null;
	quantity: number | null;
	ref: string | null;
	hold_id: number | null;
	actor: string;
	note: string | null;
}
