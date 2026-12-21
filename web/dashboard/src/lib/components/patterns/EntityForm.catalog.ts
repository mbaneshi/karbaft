import type { CatalogEntry } from '../catalog';
import EntityForm from './EntityForm.svelte';
import { PATTERN_ERRORS } from './errors';
import { FORM_CASE_EDIT, FORM_SALES_NEW } from './fixtures';

export const entry: CatalogEntry = {
	id: 'entity-form',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.1.0',
	title: 'فرم موجودیت',
	summary:
		"Creates or edits one entity through its own commands. Fields come from the description (kit controls: text, number, rial, Jalali date, select, toggle) or from a JSON schema (SchemaForm); the server's field errors appear under each field, a summary is announced and focus moves to the first field to fix.",
	component: EntityForm,
	props: [
		{ name: 'entity', type: 'EntityDescription', required: true, doc: 'Fields (or schema) and command names.' },
		{ name: 'id / version', type: 'string / number', doc: 'Absent: create. Present: update with the version last seen.' },
		{ name: 'value', type: 'Record<string, unknown>', doc: "The entity's full data; fields not in the form are sent back unchanged." },
		{ name: 'run', type: 'CommandRunner', doc: 'Default: POST /v1/commands/{name}.' },
		{ name: 'onsaved / ondeleted / oncancel / onreload', type: 'callbacks', doc: 'After a save, a delete, cancel, and the reload offered after a conflict.' },
		{ name: 'title', type: 'string', doc: "The row's name, for the delete confirmation." },
		{ name: 'idPrefix', type: 'string', doc: 'Field ids are `${idPrefix}f-<field>`.' }
	],
	variants: ['create', 'edit', 'schema (SchemaForm)'],
	slots: [],
	reads: ['--color-state-danger', '--color-border-default', '--radius-card', '--space-gap-stack', '--space-gap-inline'],
	data: { shape: 'records', fields: 'data: Record<field, unknown> (text, number, rial, YYYY-MM-DD date, select value, boolean)', source: 'the entity schema' },
	operations: {
		commands: [
			{ name: 'entity.commands.create', input: '{ data }', output: '{ id, version }' },
			{ name: 'entity.commands.update', input: '{ id, data, version }', output: '{ version }' },
			{ name: 'entity.commands.delete', input: '{ id, version }', output: '{}' }
		],
		errors: PATTERN_ERRORS
	},
	phone: 'One column; controls are full width with 44px targets; actions wrap.',
	motion: { none: 'Static; the confirmation dialog appears without animation.', full: 'Only the kit dialog transition.' },
	permissions: [],
	keyboard: 'Natural tab order through the fields, then Save, Cancel and Delete. Enter in a text field submits. After a refused save, focus moves to the first field with an error. Esc acts like Cancel (when the screen offers one): a form nothing was typed into closes at once, a changed one asks before discarding; Esc in an open list or date picker closes only that popup first.',
	fixtures: [
		{ id: 'sales-new', label: 'سفارش تازه', props: FORM_SALES_NEW },
		{ id: 'case-edit', label: 'ویرایش پرونده', props: FORM_CASE_EDIT }
	]
};
