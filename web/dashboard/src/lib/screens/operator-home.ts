import { LOCALE } from '$lib/i18n';
import { INBOX as EN_INBOX } from '$lib/messages/en/inbox';
import { USAGE as EN_USAGE } from '$lib/messages/en/usage';
import { FLEET, REQUESTS } from '$lib/messages/fleet';
import { HOME } from '$lib/messages/home';
import { USAGE } from '$lib/messages/usage';
import { INBOX } from '../../routes/inbox/messages';
import { worded, type ScreenDocument } from '.';
import file from './operator-home.json';

// In Portuguese the inbox's and the usage page's words stay English here, as this screen
// showed them before its document was one for every language: texts wait for the founder.
const words = { home: HOME, fleet: FLEET, requests: REQUESTS, inbox: LOCALE === 'pt' ? EN_INBOX : INBOX, usage: LOCALE === 'pt' ? EN_USAGE : USAGE };

/** The operator's home. */
export const OPERATOR_HOME = worded(file, words) as unknown as ScreenDocument;
