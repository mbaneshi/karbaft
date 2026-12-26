/**
 * The form widgets `SchemaForm` picks by name (`x-widget`, or inferred from
 * the JSON type). Every widget here takes the same props: `id`, `label`,
 * `field` (its schema), `error`, and a bindable `value`.
 *
 * Registry seam: a module or a pack screen adds a widget with
 * `registerWidget` before its form renders; `SchemaForm` does not change.
 * The widgets with their own contract (`blocks`, `items`, `boolean`,
 * `bale_link`, `group`) stay inside `SchemaForm`.
 */
import type { Component } from 'svelte';
import type { FieldSchema } from '$lib/types';
import Answers from './Answers.svelte';
import Color from './Color.svelte';
import DateTime from './DateTime.svelte';
import Image from './Image.svelte';
import ImageFile from './ImageFile.svelte';
import JalaliDate from './JalaliDate.svelte';
import Link from './Link.svelte';
import Markdown from './Markdown.svelte';
import Money from './Money.svelte';
import Multi from './Multi.svelte';
import Number from './Number.svelte';
import Ref from './Ref.svelte';
import Select from './Select.svelte';
import Text from './Text.svelte';
import Textarea from './Textarea.svelte';

/** What every registered widget receives. `value` is bindable. */
export interface WidgetProps {
	id: string;
	label: string;
	field: FieldSchema;
	error?: string;
	value: unknown;
}

/** `any` props: each widget narrows `value` to its own type. */
export type WidgetComponent = Component<any, Record<string, never>, 'value'>;

const BUILT_IN: Record<string, WidgetComponent> = {
	text: Text,
	textarea: Textarea,
	image: Image,
	link: Link,
	datetime: DateTime,
	date: JalaliDate,
	multi: Multi,
	markdown: Markdown,
	ref: Ref,
	image_file: ImageFile,
	color: Color,
	number: Number,
	money: Money,
	select: Select,
	answers: Answers
};

/** Names `SchemaForm` renders itself; a registration may not take them either. */
const RESERVED = ['blocks', 'items', 'boolean', 'bale_link', 'group'];

const added = new Map<string, WidgetComponent>();

/**
 * Adds a widget for `x-widget: <name>`. The name is lower-case with
 * underscores; a built-in name, or a name already taken by another
 * component, is an error (registering the same component twice is not).
 */
export function registerWidget(name: string, component: WidgetComponent): void {
	if (!/^[a-z][a-z0-9_]*$/.test(name)) throw new Error(`widget name "${name}" must be lower-case letters, digits and underscores`);
	if (name in BUILT_IN || RESERVED.includes(name)) throw new Error(`widget "${name}" is built in`);
	const held = added.get(name);
	if (held && held !== component) throw new Error(`widget "${name}" is already registered`);
	added.set(name, component);
}

/** True for a name added with `registerWidget`. */
export function isAddedWidget(name: unknown): name is string {
	return typeof name === 'string' && added.has(name);
}

/** The component for a widget name; the text field for a name nobody holds. */
export function widgetComponent(name: string): WidgetComponent {
	return BUILT_IN[name] ?? added.get(name) ?? Text;
}
