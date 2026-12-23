<script lang="ts">
	import { Badge } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { FLEET, diskText } from '$lib/messages/fleet';
	import type { CareLine } from '$lib/view/care';

	let { lines }: { lines: CareLine[] } = $props();

	const T = FLEET.care;
	const TONES = { red: 'danger', yellow: 'warning', note: 'neutral' } as const;

	function words({ code, value }: CareLine): string {
		if (value === undefined) return T[code];
		if (code === 'disk_low') return `${T[code]}: ${diskText(value)}`;
		if (code === 'errors') return `${T[code]}: ${faDigits(value)}`;
		if (value < 0) return `${T[code]}: ${T.ended}`;
		return `${T[code]}: ${faDigits(value)} ${code === 'backup_old' ? T.hours : T.days}`;
	}
</script>

{#each lines as line (line.code)}
	<span class="line" data-testid="care-{line.code}"><Badge tone={TONES[line.level]}>{words(line)}</Badge></span>
{/each}

<style>
	/* A reason is read whole: it wraps inside the column at phone width. */
	.line {
		inline-size: max-content;
		max-inline-size: 11rem;
	}
	.line :global(*) {
		white-space: normal;
	}
</style>
