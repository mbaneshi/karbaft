/**
 * The places a narrower role's home links to. A module's own folder declares its own
 * (`routes/<module>/home.ts` exports `places`), found by a glob: the shared home names no module.
 */
export interface HomePlace {
	href: string;
	label: string;
	/** What the person must hold to see the link; none means everyone. */
	permission?: string;
	/** Where it stands among the others: low first. */
	order: number;
}

const declared = import.meta.glob<{ places: HomePlace[] }>('../routes/*/home.ts', { eager: true });

export const homePlaces: HomePlace[] = Object.values(declared)
	.flatMap((m) => m.places)
	.sort((a, b) => a.order - b.order);
