import type { MenuDecl } from '$lib/menu';
import { AGENT } from '$lib/messages/agent';

export const menu: MenuDecl = { label: AGENT.nav, href: '/agent', icon: 'assistant', order: 30, section: 'assistant' };
