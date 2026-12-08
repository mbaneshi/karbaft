/** One choice in a `Select` or `Combobox`. */
export interface Option {
	value: string;
	label: string;
	disabled?: boolean;
}

/** A day range as Gregorian `YYYY-MM-DD` local days, both inclusive. */
export interface Range {
	start: string | null;
	end: string | null;
}

/** One step in the breadcrumb trail; no `href` on the current page. */
export interface Crumb {
	label: string;
	href?: string;
}
