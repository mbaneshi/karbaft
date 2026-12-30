/**
 * Where a named screen stands. A document names a screen (`"to":
 * "bazdid-pages"`), never an address: the name is the area and the page,
 * and `<area>-overview` is the area's own page. No module's path is written
 * here; a test refuses a name that no page answers.
 */
export const address = (screen: string): string => '/' + screen.replace(/-overview$/, '').replace('-', '/');
