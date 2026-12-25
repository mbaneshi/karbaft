import { NETWORK_ERROR, Problem } from '$lib/api';
import type { SendResult } from '$lib/api/channels';
import { problemMessage } from '$lib/messages';
import { CHANNELS } from '$lib/messages/channels';

export type Tone = 'muted' | 'ok' | 'warn' | 'bad';

/** The tick beside a message: its real stage, never a guess. */
export function tick(stage: string | null): { mark: string; tone: Tone } {
	switch (stage) {
		case 'queued':
			return { mark: '…', tone: 'muted' };
		case 'sent':
			return { mark: '✓', tone: 'ok' };
		case 'delivered':
			return { mark: '✓✓', tone: 'ok' };
		case 'unknown':
			return { mark: '?', tone: 'warn' };
		case 'undelivered':
			return { mark: '✗', tone: 'bad' };
		case 'failed':
			return { mark: '!', tone: 'bad' };
		case 'refused':
			return { mark: '⊘', tone: 'bad' };
		default:
			return { mark: '', tone: 'muted' };
	}
}

/** One Persian line for a refusal code; an unknown code gets the generic line, never the raw code. */
export const refusalLine = (code: string | null | undefined): string => (code && Object.hasOwn(CHANNELS.refusals, code) ? CHANNELS.refusals[code] : CHANNELS.generic);

/** The line to show after a send or a reply: empty when it went through. */
export const outcome = (r: SendResult): string => (r.refused ? refusalLine(r.refused) : '');

export function message(e: unknown): string {
	return e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
}

/** The last three characters of a number, the rest hidden. */
export const mask = (phone: unknown): string => {
	const s = String(phone ?? '');
	return s ? `…${s.slice(-3)}` : '';
};
