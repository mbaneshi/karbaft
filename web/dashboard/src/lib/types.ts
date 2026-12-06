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
	properties?: Record<string, FieldSchema>;
}

export interface Group {
	group: string;
	label: string;
	schema: ObjectSchema;
}

export type Errors = Record<string, string>;
