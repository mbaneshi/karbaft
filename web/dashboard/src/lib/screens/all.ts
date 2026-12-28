/** Every screen's document at once, for the tests. A route imports its own screen's module. */
import { type ScreenDocument, type ScreenName } from '.';
import { BAZDID_OVERVIEW } from './bazdid-overview';
import { DAFTAR_TABLE } from './daftar-table';
import { OPERATOR_HOME } from './operator-home';

export const SCREENS: Record<ScreenName, ScreenDocument> = {
	'bazdid-overview': BAZDID_OVERVIEW,
	'daftar-table': DAFTAR_TABLE,
	'operator-home': OPERATOR_HOME
};
