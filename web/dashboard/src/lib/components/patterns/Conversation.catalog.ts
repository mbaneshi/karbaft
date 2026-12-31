import type { CatalogEntry } from '../catalog';
import Conversation from './Conversation.svelte';
import { Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
import { PAGE_EXAMPLES } from '$lib/messages/pageConversation';

/** Every code a turn or its history can answer with; the message is what the person reads. */
const CODES = [
	'agent.unavailable',
	'agent.conversation_not_found',
	'ai.off',
	'ai.no_local_model',
	'agent.documents_off',
	'agent.conversation_needs_engine',
	'document.too_large',
	'document.unpacks_too_large',
	'document.too_slow',
	'document.protected',
	'document.no_text',
	'document.unreadable',
	'document.unsupported',
	'document.busy',
	'document.no_room',
	'document.not_here',
	'storage.not_found',
	'storage.too_large',
	'ai.pictures_off',
	'ai.pictures_local_only',
	'ai.picture_unreadable',
	'storage.invalid',
	'capability.missing',
	'entity.not_found',
	'auth.forbidden',
	'auth.unauthenticated',
	'validation.failed'
];
const errors = CODES.map((code) => ({ code, message: problemMessage(new Problem({ status: 400, title: '', detail: '', code })) }));

const TALK = [
	{ role: 'user', content: 'عنوان این صفحه را کوتاه‌تر و گرم‌تر کن.' },
	{ role: 'assistant', content: 'پیشنهاد دادم عنوان «دربارهٔ ما» به «ما را بشناسید» تغییر کند. پیش‌نمایش را ببینید و اگر پسندیدید تأیید کنید.' }
];

export const entry: CatalogEntry = {
	id: 'conversation',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.4.0',
	title: 'گفت‌وگو با دستیار',
	summary:
		'The conversation with the assistant: messages (the person on the start side, the assistant on the end side), example requests while it is empty, a "thinking" line with the seconds passed while a turn runs, an error panel, and the message line (Enter sends, Shift+Enter is a new line; on a touch screen Enter is a new line and the button sends). On the screen variant the line stays at the bottom once there is a message; on a narrow screen the key hint is for a screen reader only. The box grows with its text and stays usable while a turn runs; a message that failed comes back into it. A turn that proposes a change hands its changeset id to the screen, which shows the proposal where it fits: the assistant screen as a card, the page editor in its preview frame. The conversation never approves anything itself. On a site whose assistant runs on the engine a person can attach one document to a message; its text is read for that turn only.',
	component: Conversation,
	props: [
		{ name: 'idPrefix', type: 'string', doc: "Default 'agent'. Element ids are `${idPrefix}-message` and `${idPrefix}-conversation`." },
		{ name: 'label', type: 'string', doc: 'Accessible name of the conversation region. Default «گفت‌وگو»; unique when a screen shows several.' },
		{ name: 'storageKey', type: 'string | null', doc: 'sessionStorage key for the conversation id, restored on load; null keeps nothing.' },
		{ name: 'context', type: "{ type: 'page'; id: string } | null", doc: 'What the turns are about; the server checks it and tells the model.' },
		{ name: 'examples', type: 'readonly string[]', doc: 'Requests offered while empty. Default: the assistant screen examples.' },
		{ name: 'initial / error', type: 'ChatMessage[] / string', doc: 'Starting messages and error (fixtures).' },
		{ name: 'variant', type: "'screen' | 'panel'", doc: 'screen grows with the page; panel scrolls inside 32rem.' },
		{ name: 'views', type: 'boolean', doc: 'Default false. True: each turn says it can draw a view, and a reply that carries one gets it under its text (pattern `answer-view`): the newest drawn, each older one behind a button.' },
		{ name: 'readonly', type: 'boolean', doc: 'Default false. True: the messages are shown and nothing can be written: the empty state with its examples and the message form are left out.' },
		{ name: 'busy / count', type: 'boolean / number (bindable)', doc: 'A turn is running; how many messages are visible.' },
		{ name: 'onproposal', type: '(changesetId: string) => void | Promise<void>', doc: 'Called when a turn proposes a change.' },
		{ name: 'under / placed', type: 'Snippet<[changesetId]> / string[] (bindable)', doc: 'With `under`, a proposal is drawn under the reply that made it; `placed` names those. The pair is kept in sessionStorage beside the conversation id (`<storageKey>.proposals`: ids and a position, no text).' },
		{ name: 'records / placedRecords', type: 'Snippet<[proposalIds]> / string[] (bindable)', doc: 'With `records`, the records a reply proposed are drawn under it; kept the same way, ids only.' },
		{ name: 'open(id) / current', type: '(id) => Promise<boolean> / string | null (bindable)', doc: 'Shows an earlier conversation and carries on in it; `current` is the one on screen.' },
		{ name: 'startOver()', type: 'method', doc: 'Forgets the conversation and its stored id.' }
	],
	variants: ['screen', 'panel'],
	slots: [],
	reads: [
		'--space-gap-stack',
		'--space-gap-inline',
		'--space-inset-card',
		'--radius-card',
		'--color-surface-raised',
		'--color-surface-selected',
		'--color-border-default',
		'--color-border-strong',
		'--color-text-muted',
		'--font-size-sm',
		'--font-size-lg'
	],
	data: {
		shape: 'records',
		fields: 'messages: { role: user | assistant, content, view? }[] (tool messages never reach it; the server hides its context line; `view` is the root node of a reply\'s view tree)',
		source: 'agent.ChatReply, GET /v1/agent/conversations/{id}'
	},
	operations: {
		commands: [
			{ name: 'POST /v1/agent/chat', input: "{ text, conversation_id?, context?: { type: 'page', id }, views?: true, document?: file id }", output: '{ conversation_id, reply, changeset_id, view, document?: { truncated, chars, pages_read, pages_total } }' },
			{ name: 'GET /v1/agent/conversations/{id}', input: '-', output: '{ messages: { role, content, view? }[] }' }
		],
		errors
	},
	phone: 'One column; bubbles take up to 90 % of the width; the example buttons are full width and wrap; the send button keeps the touch size.',
	motion: { none: 'Static.', full: 'Static; only the kit button spinner while a turn runs.' },
	permissions: ['agent:chat', 'page:read (with a page context)', 'storage:read and storage:write (to attach a document)'],
	keyboard: 'Tab reaches each example (Enter fills the box and focuses it), then the file button where documents are taken, the message box and the send button. In the box Enter sends and Shift+Enter starts a new line (touch: Enter is a new line). Focus stays in the box after sending.',
	fixtures: [
		{ id: 'empty', label: 'گفت‌وگوی خالی با نمونه‌ها', props: { idPrefix: 'cv-empty', label: 'گفت‌وگوی خالی' } },
		{ id: 'page', label: 'گفت‌وگو دربارهٔ یک صفحه', props: { idPrefix: 'cv-page', label: 'گفت‌وگو دربارهٔ صفحه', variant: 'panel', examples: PAGE_EXAMPLES, initial: TALK } },
		{ id: 'thinking', label: 'دستیار در حال نوشتن', props: { idPrefix: 'cv-busy', label: 'گفت‌وگو در حال پاسخ', initial: TALK.slice(0, 1), busy: true } },
		{ id: 'error', label: 'دستیار در دسترس نیست', props: { idPrefix: 'cv-error', label: 'گفت‌وگو با خطا', initial: TALK.slice(0, 1), error: errors[0].message } }
	]
};
