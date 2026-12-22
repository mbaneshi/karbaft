/**
 * Who gets the operator home, and where it is first (#804, step 1).
 *
 * The operator home is one read-only screen for running the business:
 * what waits for a decision, every host and site, the site requests in
 * progress, money and usage. It is offered only on the control room, to a
 * person who holds `fleet:read`. The dashboard asks none of its four reads
 * before this gate has passed, and each read's route keeps its own check.
 */
import { me } from '$lib/api/auth';
import { siteInfo } from '$lib/api/site';
import { allowed } from '$lib/menu';

/**
 * Whether the operator home is the first screen of the control room: the
 * home address draws it there in place of the site overview, which keeps
 * the address `/overview`. Set this to `false` to put the site overview
 * back at the home address on every site, with no wait: the operator home
 * is then at `/control`, with its own menu entry.
 */
export const OPERATOR_HOME_FIRST: boolean = true;

/** What a person must hold to get the operator home: what the fleet's status asks. */
export const HOME_PERMISSION = 'fleet:read';

/**
 * Whether this person, on this site, gets the operator home. It asks who
 * the site is first, and who the person is only on the control room. Any
 * failure answers no.
 */
export async function operator(): Promise<boolean> {
	try {
		const site = await siteInfo();
		if (site.control_room !== true) return false;
		const user = await me();
		return allowed(user.perms, HOME_PERMISSION);
	} catch {
		return false;
	}
}
