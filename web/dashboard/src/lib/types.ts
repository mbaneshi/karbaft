export interface FieldSchema {
	type?: string | string[];
	items?: FieldSchema;
	$ref?: string;
	enum?: (string | number)[];
	maxLength?: number;
	minLength?: number;
	pattern?: string;
	minimum?: number;
	maximum?: number;
	'x-label'?: string;
	'x-widget'?: string;
	/** On a `blocks` field: the block types the editor may add. */
	'x-blocks'?: BlockDef[];
}

export interface BlockDef {
	type: string;
	label: string;
	schema: ObjectSchema;
}

export interface ObjectSchema {
	type?: string;
	$defs?: Record<string, ObjectSchema>;
	required?: string[];
	properties?: Record<string, FieldSchema>;
}

export interface Group {
	group: string;
	label: string;
	schema: ObjectSchema;
}

export type Errors = Record<string, string>;

export interface EntityInfo {
	type: string;
	label: string;
	label_plural: string;
	title_field: string;
	schema: ObjectSchema;
}

export interface ModuleInfo {
	id: string;
	version: string;
	label: string;
	enabled: boolean;
	reason: string | null;
	entities: EntityInfo[];
	settings: Group[];
}

export interface EntityRow {
	id: string;
	version: number;
	data: Record<string, unknown>;
	updated_at?: string;
}

export interface Revision {
	at: string;
	actor: string;
	/** Bare verb: created / updated / deleted. */
	event: string;
	version: number;
	data: Record<string, unknown>;
}

export interface PageBlock {
	id: string;
	type: string;
	props: Record<string, unknown>;
}

export interface PageDoc {
	slug: string;
	title: string;
	published: boolean;
	doc: { sections: { blocks: PageBlock[] }[] };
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
	stale: boolean;
}

export interface ChatMessage {
	role: string;
	content: string;
}

export interface ChatReply {
	conversation_id: string;
	reply: string;
	changeset_id: string | null;
}
