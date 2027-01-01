/** What a published page's headings get wrong, if anything. A hint for who publishes; nothing is stored. */
export interface HeadingFaults {
	/** The first place a level is skipped going down, as `[from, to]`. */
	skip: [number, number] | null;
	/** How many main (`h1`) headings, when more than one. */
	mains: number | null;
}

export function headingFaults(html: string): HeadingFaults {
	const levels = Array.from(
		new DOMParser().parseFromString(html, 'text/html').querySelectorAll('h1,h2,h3,h4,h5,h6'),
		(h) => Number(h.tagName[1])
	);
	const at = levels.findIndex((level, i) => i > 0 && level > levels[i - 1] + 1);
	const mains = levels.filter((level) => level === 1).length;
	return {
		skip: at > 0 ? [levels[at - 1], levels[at]] : null,
		mains: mains > 1 ? mains : null
	};
}
