/** An integer rial amount in Persian digits, e.g. «۱۲٬۰۰۰ ریال». */
export function rial(n: number): string {
	return `${n.toLocaleString('fa-IR')} ریال`;
}
