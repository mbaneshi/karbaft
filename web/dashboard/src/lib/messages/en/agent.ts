import type { DocumentNote } from '$lib/types';
import { rial } from './format';

export const AGENT = {
	nav: 'Assistant',
	intro: 'Say in plain words what you want. The assistant proposes changes, and nothing is published until you approve.',
	send: 'Send',
	thinking: 'The assistant is writing a reply…',
	message: 'Your message',
	messageHint: 'Enter sends; Shift+Enter starts a new line.',
	messageHintTouch: 'Enter starts a new line; use the send button.',
	secondsUnit: 's',
	conversation: 'Conversation',
	you: 'You',
	assistant: 'Assistant reply',
	newConversation: 'New conversation',
	past: 'Earlier conversations',
	untitled: 'Untitled conversation',
	retry: 'Try again',
	noPast: 'You have no conversations yet.',
	pastKept: 'Your newest 20 conversations, those on Bale and in the page editor included. Each is kept for 90 days.',
	emptyTitle: 'What would you like from the assistant?',
	emptyText: 'Try one of these or write your own request.',
	preview: 'Preview',
	previewTab: 'Open in a new tab',
	recorded: 'Recorded with your approval.',
	seeRecord: 'See it',
	editRecord: 'Edit',
	otherFields: 'Other fields',
	savedEdit: 'What you wrote is saved.',
	oldWaits: 'The earlier proposal is still waiting; refuse it in:',
	recordChanged: 'This record changed after the proposal. This is how it is now; nothing was written over.',
	refused: 'Refused; nothing changed. If something should be different, write it.',
	whoApproves: "Approving this is the site's main manager's to do.",
	notWaiting: 'This proposal is not in the waiting list.',
	notShown: 'This proposal could not be shown here.',
	approve: 'Approve and publish',
	reject: 'Reject',
	before: 'Before',
	after: 'Proposed',
	added: 'Added',
	removed: 'Removed',
	moved: 'Moved',
	published: 'Published',
	rejected: 'Rejected',
	viewPage: 'View page',
	pending: 'Pending suggestions',
	pendingIntro: 'Review the changes before they are published, then approve or reject them.',
	proposed: 'Awaiting approval',
	fromFile: 'Based on an attached file',
	stale: 'Out of date',
	fieldTitle: 'Title',
	fieldSlug: 'Address',
	fieldPublished: 'Published',
	yes: 'Yes',
	no: 'No',
	otherOps: 'Other actions with no preview',
	newPiece: 'New piece',
	version: 'version',
	toVersion: 'to',
	viewLabel: "The answer's view",
	viewShow: 'Show the view',
	viewOlder: 'This view is drawn from your data each time it is opened.',
	viewNow: 'These figures were read from your data just now; the assistant neither saw nor wrote them.',
	viewFailed: 'This view cannot be shown.',
	viewEmptyTitle: 'There is no data for this view yet',
	viewEmptyText: 'It will show here once there is some.',
	attach: 'Attach a document',
	attachNotice: 'The document’s text goes to the assistant with this message only; later questions do not see it. The file itself stays in Files.',
	detach: 'Remove the document',
	attachNoRoom: 'There is not enough free memory to read a file now. Try again later.',
	attachPicture: 'Attach a picture',
	pictureNotice: 'The picture is sent to the online model as it is; what is written inside it is not hidden. A picture is kept with this chat’s files, like a document; earlier pictures stay under Files.',
	pictureAttaching: 'Uploading the picture…',
	detachPicture: 'Remove the picture',
	pictureAttached: 'Picture attached'
};

export const AGENT_EXAMPLES = [
	'Create an "About us" page with a short introduction to the business.',
	'Make the home page title warmer and shorter.',
	'Suggest three frequently asked questions about opening hours and how to get in touch.'
];

export const assistantOff = (owner: boolean, operator: string) =>
	owner
		? `The assistant is not switched on for this site yet; ask ${operator || 'your service provider'} to switch it on.`
		: "The assistant is not switched on for this site yet; ask the site's manager.";

export const useExampleLabel = (t: string) => `Write this request: ${t}`;

export const viewNth = (n: number) => `The answer's view ${n}`;

export const attachedName = (name: string) => `Attached document: ${name}`;
const NOTES: Record<DocumentNote, (count: number) => string> = {
	picture_pages: (count) => `${count} page(s) were pictures and were not read.`,
	picture_text: () => 'Words inside pictures are not read.',
	headers_footers: () => 'Headers and footers were not read.',
	footnotes: () => 'Footnotes were not read.',
	comments: () => 'Comments were not read.',
	hidden_sheets: () => 'Hidden sheets were read too.',
	hidden_rows: () => 'Hidden rows or columns were read too.'
};
export const documentNote = (kind: DocumentNote, count = 0) => NOTES[kind](count);
export const documentTooLarge = (bytes: number) =>
	`The document must be smaller than ${Math.floor((bytes / 1048576) * 10) / 10} MB.`;
export const attachLimit = (bytes: number) => `Up to about ${Math.floor((bytes / 1048576) * 10) / 10} MB`;
export const readPages = (read: number, total: number) => `Only pages 1 to ${read} of ${total} were read.`;
export const readStart = (chars: number) => `Only the beginning of the document was read (${chars.toLocaleString('en')} characters).`;

export const stoppedReply = (charged?: number) => {
	const cost =
		charged === undefined
			? 'The amount taken from the wallet cannot be shown here; see the wallet page.'
			: charged === 0
				? 'Nothing was taken from the wallet for this message.'
				: `${rial(charged)} were taken from the wallet for this message.`;
	return `The assistant was stopped part-way and your answer is not finished. ${cost} Send your message again once it is running.`;
};
