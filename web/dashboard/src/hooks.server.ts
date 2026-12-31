// The server side of the build only: the dashboard is a client program, and
// this runs where its one page is made from app.html.
import { dev } from '$app/environment';
import { base } from '$app/paths';
import type { Handle } from '@sveltejs/kit';
import { wordsHead } from '../scripts/words-head.mjs';

export const handle: Handle = ({ event, resolve }) =>
	resolve(event, { transformPageChunk: ({ html }) => (dev ? html : html.replace('<!-- karb:words -->', () => wordsHead(base))) });
