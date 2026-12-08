/** One report's request state; a newer request always wins over a slower older one. */
import { untrack } from 'svelte';
import { NETWORK_ERROR, Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';

export class Loaded<T> {
	data = $state<T | null>(null);
	status = $state<'loading' | 'ready' | 'error'>('loading');
	error = $state('');
	#seq = 0;
	#last: (() => Promise<T>) | null = null;

	/**
	 * Start a request; `quiet` keeps the current data on screen (live polling).
	 * Safe to call from an effect: it reads no state the effect would track.
	 */
	async run(fetcher: () => Promise<T>, quiet = false): Promise<void> {
		const mine = ++this.#seq;
		this.#last = fetcher;
		untrack(() => {
			if (!quiet || this.data === null) this.status = 'loading';
		});
		try {
			const d = await untrack(fetcher);
			if (mine !== this.#seq) return;
			this.data = d;
			this.status = 'ready';
			this.error = '';
		} catch (e) {
			if (mine !== this.#seq) return;
			this.error = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			this.status = 'error';
		}
	}

	retry = () => (this.#last ? this.run(this.#last) : undefined);
}
