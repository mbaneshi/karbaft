import { getContext, setContext } from 'svelte';

/**
 * Whether the screen in view may only be read: its module's paid period ended
 * (or it is locked with rows still the owner's). The layout sets it; writing
 * controls ask through `Write`. The server's refusal stays the real lock.
 */
const KEY = Symbol.for('karb.readOnly');

export const setReadOnly = (read: () => boolean): void => void setContext(KEY, read);

export const useReadOnly = (): (() => boolean) => getContext<() => boolean>(KEY) ?? (() => false);

/** For a test: the context a read-only screen is rendered in. */
export const readOnlyContext = () => new Map([[KEY, () => true]]);
