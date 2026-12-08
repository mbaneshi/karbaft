/** Small scale helpers for the hand-written SVG charts. */

/** «Nice» ticks covering [min, max]: steps of 1, 2 or 5 × 10ⁿ. Always includes 0 when min ≥ 0. */
export function niceTicks(min: number, max: number, count = 4): number[] {
	if (!Number.isFinite(min) || !Number.isFinite(max)) return [0, 1];
	if (min > 0) min = 0;
	if (max <= min) return [min, min + 1];
	const raw = (max - min) / Math.max(1, count);
	const mag = 10 ** Math.floor(Math.log10(raw));
	const step = [1, 2, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? 10 * mag;
	const lo = Math.floor(min / step) * step;
	const hi = Math.ceil(max / step) * step;
	const ticks: number[] = [];
	for (let v = lo; v <= hi + step / 2; v += step) ticks.push(Math.round(v / step) * step);
	return ticks;
}

/** A linear map from a domain to a range. */
export function linear([d0, d1]: [number, number], [r0, r1]: [number, number]): (v: number) => number {
	const k = d1 === d0 ? 0 : (r1 - r0) / (d1 - d0);
	return (v) => r0 + (v - d0) * k;
}

/** Which of `n` evenly spread labels to print so that at most `fit` show; first and last always. */
export function thin(n: number, fit: number): Set<number> {
	const keep = new Set<number>();
	if (n <= 0) return keep;
	const every = Math.max(1, Math.ceil(n / Math.max(1, fit)));
	for (let i = 0; i < n; i += every) keep.add(i);
	keep.add(n - 1);
	const prev = n - 1 - ((n - 1) % every);
	if (prev > 0 && (n - 1) % every !== 0 && (n - 1) % every < every / 2) keep.delete(prev);
	return keep;
}

/** The CSS colour of categorical slot `i` (0-based); past the sixth, the neutral "other". */
export function seriesColor(i: number): string {
	return i < 6 ? `var(--color-data-series-${i + 1})` : 'var(--color-data-other)';
}

/** Five sequential bins for a choropleth, light to dark, mixed from series 1 onto the surface. */
export const SEQ_STEPS = [18, 36, 56, 78, 100] as const;
export function seqColor(step: number): string {
	return `color-mix(in oklab, var(--color-data-series-1) ${SEQ_STEPS[step]}%, var(--color-surface-raised))`;
}

/**
 * A bar as a path with only its data end rounded (radius `r`), anchored to the
 * baseline. `end` is the side away from the baseline.
 */
export function barPath(x: number, y: number, w: number, h: number, r: number, end: 'top' | 'left' | 'right'): string {
	if (w <= 0 || h <= 0) return '';
	const f = (n: number) => n.toFixed(1);
	if (end === 'top') {
		const k = Math.min(r, w / 2, h);
		return `M${f(x)} ${f(y + h)}V${f(y + k)}Q${f(x)} ${f(y)} ${f(x + k)} ${f(y)}H${f(x + w - k)}Q${f(x + w)} ${f(y)} ${f(x + w)} ${f(y + k)}V${f(y + h)}Z`;
	}
	const k = Math.min(r, h / 2, w);
	if (end === 'left')
		return `M${f(x + w)} ${f(y)}H${f(x + k)}Q${f(x)} ${f(y)} ${f(x)} ${f(y + k)}V${f(y + h - k)}Q${f(x)} ${f(y + h)} ${f(x + k)} ${f(y + h)}H${f(x + w)}Z`;
	return `M${f(x)} ${f(y)}H${f(x + w - k)}Q${f(x + w)} ${f(y)} ${f(x + w)} ${f(y + k)}V${f(y + h - k)}Q${f(x + w)} ${f(y + h)} ${f(x + w - k)} ${f(y + h)}H${f(x)}Z`;
}
