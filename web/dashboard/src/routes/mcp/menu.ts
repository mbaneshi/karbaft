import type { MenuDecl } from '$lib/menu';
import { MCP } from '$lib/messages/mcp';

/** «دسترسی دستیارهای بیرونی» (#459): only when the site's `mcp` module is on. */
export const menu: MenuDecl = ({ modules }) =>
	modules?.includes('mcp')
		? [{ label: MCP.nav, href: '/mcp', icon: 'device-mobile', order: 32, permission: 'mcp:manage', section: 'assistant' }]
		: [];
