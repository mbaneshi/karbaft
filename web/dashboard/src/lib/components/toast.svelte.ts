/** Toasts: short, non-blocking notices shown by `<Toaster />` in the frame. */
export type ToastTone = 'info' | 'success' | 'danger';
export interface Toast {
	id: number;
	text: string;
	tone: ToastTone;
	/** One thing to do about it, such as undoing what was just done. */
	action?: { label: string; run: () => void };
}

class Toasts {
	items = $state<Toast[]>([]);
	#next = 1;

	/** Show a toast; it closes itself after `ms` (0 keeps it until closed). Returns its id. */
	show(text: string, tone: ToastTone = 'info', ms = 5000, action?: Toast['action']): number {
		const id = this.#next++;
		this.items.push({ id, text, tone, action });
		if (ms > 0) setTimeout(() => this.dismiss(id), ms);
		return id;
	}

	dismiss(id: number) {
		this.items = this.items.filter((t) => t.id !== id);
	}
}

export const toasts = new Toasts();
