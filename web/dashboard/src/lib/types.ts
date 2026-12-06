export interface FieldSchema {
	type?: string;
	enum?: (string | number)[];
	maxLength?: number;
	minLength?: number;
	pattern?: string;
	minimum?: number;
	maximum?: number;
	'x-label'?: string;
	'x-widget'?: string;
}

export interface ObjectSchema {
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
