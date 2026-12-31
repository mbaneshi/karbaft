/** Desktop sidebar as an icon-only rail (polish note 66): `'1'` when on. */
export const RAIL_KEY = 'karb.dashboard.rail';

function storedRail(): boolean {
	try {
		return localStorage.getItem(RAIL_KEY) === '1';
	} catch {
		return false;
	}
}

class NavSections {
	rail = $state(storedRail());

	setRail(value: boolean) {
		this.rail = value;
		try {
			localStorage.setItem(RAIL_KEY, value ? '1' : '0');
		} catch {
			// private mode: the choice lasts for this visit only
		}
	}

	/** Read the stored state again (tests). */
	reload() {
		this.rail = storedRail();
	}
}

export const navSections = new NavSections();
