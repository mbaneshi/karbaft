/**
 * The UI catalog's description format for dashboard components (spec
 * `2026-12-08-ui-catalog-design.md`, FD-27). Every catalog entry has one
 * description module next to its code, `<Component>.catalog.ts`, exporting
 * `entry: CatalogEntry`. The `/dev-kit/catalog` gallery and the conformance
 * tests are generated from these descriptions; nothing is written twice.
 *
 * Registry seam: a new entry is a new `*.catalog.ts` file; nothing else
 * changes (`CATALOG` collects them).
 */
import type { Component } from 'svelte';

export type EntryKind = 'component' | 'pattern';

/** The data shape a data-driven entry reads (spec: "data and operation contract"). */
export type DataShape = 'scalar' | 'series' | 'ranking' | 'records' | 'table';

export interface PropDoc {
	name: string;
	/** TypeScript type, as written in the component. */
	type: string;
	required?: boolean;
	doc: string;
}

export interface DataContract {
	shape: DataShape;
	/** The typed fields, in words; the type names refer to `$lib/api/*` or the component. */
	fields: string;
	/** The API contract the shape comes from, e.g. `daftar.BrowsePage`. */
	source?: string;
}

/** Sample props and data, rendered in the gallery and in every conformance run. */
export interface Fixture {
	/** Unique in the entry; used in test ids and screenshot names. */
	id: string;
	/** What this fixture shows, in Persian. */
	label: string;
	props: Record<string, any>;
	/**
	 * Optional: a small wrapper, `<Name>.story.svelte` next to the component,
	 * that composes the real component with what plain props cannot express
	 * (a trigger, a snippet, a store call). The gallery renders the story with
	 * `props` instead of the component. Kit components and tokens only.
	 */
	story?: Component<any>;
	/**
	 * Visible only while open (a dialog, a sheet, a tooltip, a toast). The
	 * story renders closed, with one trigger that carries `data-overlay-trigger`
	 * and reports `data-state` (`closed`, or a value containing `open`), as Bits
	 * UI triggers do. The conformance run opens one overlay at a time through
	 * that trigger, screenshots and audits it open, closes it with Escape and
	 * expects focus back on the trigger. Needs a `story`.
	 */
	overlay?: true;
	/**
	 * How the conformance run opens an overlay: `press` (Enter on the focused
	 * trigger, the default) or `focus` (keyboard focus alone, for a tooltip).
	 */
	opensOn?: 'press' | 'focus';
}

/** What the gallery renders for a fixture: its story when it has one, otherwise the entry's component. */
export function fixtureView(entry: CatalogEntry, f: Fixture): Component<any> {
	return f.story ?? entry.component;
}

/**
 * The data attributes of a fixture's gallery section. The conformance spec
 * reads them from the page: `data-fixture` always, `data-overlay` (how it
 * opens) only for an overlay fixture, so a plain fixture renders as before.
 */
export function fixtureAttrs(f: Fixture): Record<string, string> {
	return f.overlay ? { 'data-fixture': f.id, 'data-overlay': f.opensOn ?? 'press' } : { 'data-fixture': f.id };
}

/**
 * What a data-driven entry may do (spec: "data and operation contract"):
 * the commands it calls by name through the command layer, and every error
 * code it can show, with the Persian message the person sees.
 */
export interface OperationContract {
	commands: { name: string; input: string; output: string }[];
	errors: { code: string; message: string }[];
}

export interface CatalogEntry {
	/** Kebab-case, unique across the catalog; the gallery path segment. */
	id: string;
	kind: EntryKind;
	surface: 'dashboard';
	/** Bumped on any visible or behavioural change (semver). */
	version: string;
	/** Persian display name. */
	title: string;
	summary: string;
	component: Component<any>;
	/**
	 * A composable entry points at its view Definition (`GET /v1/views`),
	 * whose schema replaces the prose props (UI primitives stage 6b-1, U10).
	 */
	definition?: string;
	/** The props in words; an entry has these or a `definition`, never both. */
	props?: PropDoc[];
	/** The layout variants that are allowed. */
	variants: string[];
	/** Snippet props. */
	slots: string[];
	/** The theme choices and tokens it reads. */
	reads: string[];
	/** Present for data-driven entries. */
	data?: DataContract;
	/** Present for entries that call commands or can show error codes. */
	operations?: OperationContract;
	/** Behaviour on phones (container queries). */
	phone: string;
	/** Behaviour at each motion level. */
	motion: { none: string; full: string };
	/** Permissions it needs; empty when the screen decides. */
	permissions: string[];
	/** Keyboard behaviour, for the walk tests. */
	keyboard?: string;
	fixtures: Fixture[];
}

const modules = import.meta.glob<CatalogEntry>('./**/*.catalog.ts', { eager: true, import: 'entry' });
/** The layout views live beside `ViewTree` (stage 6b-1). */
const views = import.meta.glob<CatalogEntry>('../view/*.catalog.ts', { eager: true, import: 'entry' });

/** Every catalog entry, by id order. */
export const CATALOG: CatalogEntry[] = [...Object.values(modules), ...Object.values(views)].sort((a, b) => a.id.localeCompare(b.id));

export function entryById(id: string): CatalogEntry | undefined {
	return CATALOG.find((e) => e.id === id);
}
