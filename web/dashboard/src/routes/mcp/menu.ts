import type { MenuDecl } from '$lib/menu';
import { MCP } from '$lib/messages/mcp';
import { NOTICES } from '$lib/messages/notices';

/** «دسترسی دستیارهای بیرونی» (#459): only when the site's `mcp` module is on. */
export const menu: MenuDecl = ({ modules }) =>
	modules?.includes('mcp')
		? [
				{ label: MCP.nav, href: '/mcp', icon: 'device-mobile', order: 32, permission: 'mcp:manage', section: 'assistant' },
				{ label: NOTICES.nav, href: '/mcp/notices', icon: 'megaphone', order: 33, permission: 'mcp:manage', section: 'assistant' }
			]
		: [];
