import type { CatalogEntry } from './catalog';
import LoadState from './LoadState.svelte';
import Story from './LoadState.story.svelte';

const names = ['نمونهٔ یک', 'نمونهٔ دو'];

export const entry: CatalogEntry = {
	id: 'load-state',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'وضعیت داده',
	summary:
		'Waiting, failed, empty, or the content: one order everywhere, out of the skeleton, the error panel and the empty state. Give it what was loaded and why it failed; the content goes inside. `small` says the same in one line, for a card, a dialog or a side list.',
	component: LoadState,
	props: [
		{ name: 'value', type: 'T | null | undefined', required: true, doc: 'What was loaded. Null or undefined: still waiting.' },
		{ name: 'error', type: 'string | null', doc: 'Why it did not come. Wins over everything else.' },
		{ name: 'onretry', type: '() => void | Promise<void>', doc: 'Shows a retry button with the error.' },
		{ name: 'isEmpty', type: '(value: T) => boolean', doc: 'When a loaded value counts as nothing. By itself: an empty list.' },
		{ name: 'emptyTitle', type: 'string', doc: 'Defaults to «چیزی اینجا نیست».' },
		{ name: 'emptyText', type: 'string', doc: 'Why it is empty, or what fills it.' },
		{ name: 'emptyIcon', type: 'string', doc: 'An icon name from the kit set; not in small.' },
		{ name: 'lines', type: 'number', doc: 'Bars while waiting (default 4); one in small.' },
		{ name: 'small', type: 'boolean', doc: 'One line instead of a box.' }
	],
	variants: ['waiting', 'failed', 'empty', 'content', 'small'],
	slots: ['children', 'emptyAction'],
	reads: ['--color-text-muted', 'and what Skeleton, ErrorPanel, ErrorLine and EmptyState read'],
	phone: 'As the part it shows.',
	motion: { none: 'Static.', full: 'The skeleton shimmers while waiting.' },
	permissions: [],
	fixtures: [
		{ id: 'waiting', label: 'در انتظار', story: Story, props: { value: null } },
		{ id: 'failed', label: 'باز نشد', story: Story, props: { value: null, error: 'ارتباط با سرور برقرار نشد.', onretry: () => {} } },
		{ id: 'empty', label: 'خالی', story: Story, props: { value: [], emptyTitle: 'هنوز پیامی نیست', emptyText: 'وقتی فرمی پر شود، اینجا می‌آید.' } },
		{ id: 'content', label: 'محتوا', story: Story, props: { value: names } },
		{ id: 'small-waiting', label: 'کوچک، در انتظار', story: Story, props: { value: null, small: true } },
		{ id: 'small-failed', label: 'کوچک، باز نشد', story: Story, props: { value: null, small: true, error: 'فهرست باز نشد.', onretry: () => {} } },
		{ id: 'small-empty', label: 'کوچک، خالی', story: Story, props: { value: [], small: true, emptyTitle: 'هنوز پیامی نیست.' } }
	]
};
