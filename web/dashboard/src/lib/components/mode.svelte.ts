/**
 * Colour mode (light or dark), stored in localStorage under `MODE_KEY`.
 * With nothing stored the system preference decides. The mode is written
 * to `<html data-mode>`, which the generated tokens (`$lib/tokens/tokens.css`) read.
 */
export type Mode = 'light' | 'dark';
export const MODE_KEY = 'ground.dashboard.mode';

function stored(): Mode | null {
	try {
		const v = localStorage.getItem(MODE_KEY);
		return v === 'light' || v === 'dark' ? v : null;
	} catch {
		return null;
	}
}

function system(): Mode {
	return typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

function apply(m: Mode) {
	if (typeof document !== 'undefined') document.documentElement.dataset.mode = m;
}

class ColorMode {
	current = $state<Mode>('light');

	/** Read the stored or system mode and apply it; call once at start. */
	init() {
		this.current = stored() ?? system();
		apply(this.current);
	}

	set(m: Mode) {
		this.current = m;
		apply(m);
		try {
			localStorage.setItem(MODE_KEY, m);
		} catch {
			// private mode or storage full: the choice lasts for this page only
		}
	}

	toggle() {
		this.set(this.current === 'dark' ? 'light' : 'dark');
	}
}

export const colorMode = new ColorMode();
