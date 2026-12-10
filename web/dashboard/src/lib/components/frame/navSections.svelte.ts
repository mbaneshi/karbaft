/**
 * Which menu sections are open (polish note 26), shared by the side menu and
 * the phone drawer and stored in localStorage under `NAV_KEY`. A section the
 * user never touched starts closed; the one holding the current page is
 * opened on every navigation (`reveal`).
 */
export const NAV_KEY = 'ground.dashboard.nav';
/** Desktop sidebar as an icon-only rail (polish note 66): `'1'` when on. */
export const RAIL_KEY = 'ground.dashboard.rail';

function storedRail(): boolean {
	try {
		return localStorage.getItem(RAIL_KEY) === '1';
	} catch {
		return false;
	}
}

function stored(): Record<string, boolean> {
	try {
		const v: unknown = JSON.parse(localStorage.getItem(NAV_KEY) ?? '{}');
		if (!v || typeof v !== 'object' || Array.isArray(v)) return {};
		return Object.fromEntries(Object.entries(v).filter(([, b]) => typeof b === 'boolean')) as Record<string, boolean>;
	} catch {
		return {};
	}
}

class NavSections {
	open = $state<Record<string, boolean>>(stored());
	rail = $state(storedRail());

	setRail(value: boolean) {
		this.rail = value;
		try {
			localStorage.setItem(RAIL_KEY, value ? '1' : '0');
		} catch {
			// private mode: the choice lasts for this visit only
		}
	}

	isOpen(id: string): boolean {
		return this.open[id] === true;
	}

	set(id: string, value: boolean) {
		if (this.open[id] === value) return;
		this.open = { ...this.open, [id]: value };
		try {
			localStorage.setItem(NAV_KEY, JSON.stringify(this.open));
		} catch {
			// private mode: the choice lasts for this visit only
		}
	}

	toggle(id: string) {
		this.set(id, !this.isOpen(id));
	}

	/** Open the section holding the current page. */
	reveal(id: string | undefined) {
		if (id) this.set(id, true);
	}

	/** Read the stored state again (tests). */
	reload() {
		this.open = stored();
		this.rail = storedRail();
	}
}

export const navSections = new NavSections();
