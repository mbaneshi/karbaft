import { runCommand } from './commands';

/**
 * `crm.opportunity.attach_demo`: stores the demo address on an opportunity and
 * returns its tracking tag and public path (`/d/<tag>`). Attaching again keeps
 * the tag, so a link already sent stays valid.
 */
export const attachDemo = (opportunity: string, demoUrl: string) =>
	runCommand<{ tag: string; link_path: string }>('crm.opportunity.attach_demo', { opportunity, demo_url: demoUrl });
