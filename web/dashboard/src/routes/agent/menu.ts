import type { MenuDecl, MenuEntry } from '$lib/menu';
import { AGENT } from '$lib/messages/agent';

const entry: MenuEntry = { label: AGENT.nav, href: '/agent', icon: 'assistant', order: 30, permission: 'agent:chat', section: 'assistant' };

/** Without an assistant the entry only leads to what was already said, and only if there is any. */
export const menu: MenuDecl = ({ assistant, pastChats }) =>
	assistant === false ? (pastChats ? [{ ...entry, label: AGENT.past }] : []) : [entry];
