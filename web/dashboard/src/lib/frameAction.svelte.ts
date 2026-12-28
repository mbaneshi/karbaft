import { getContext, setContext } from 'svelte';

/**
 * The main action of a page, handed from its content to its header. A page
 * drawn from data knows what "new" means only inside the pattern, and the
 * button belongs beside the title. The route calls `provideFrameAction`; the
 * header draws what is offered. Without it the pattern keeps its own button.
 */
export interface FrameAction {
	label: string;
	run: () => void;
}
const KEY = Symbol.for('karb.frameAction');

export class Frame {
	action = $state.raw<FrameAction | null>(null);

	/** Offers an action; the answer takes it back, unless another took its place. */
	offer(action: FrameAction): () => void {
		this.action = action;
		return () => {
			if (this.action === action) this.action = null;
		};
	}
}

export const provideFrameAction = (): Frame => setContext(KEY, new Frame());

export const useFrameAction = (): Frame | undefined => getContext<Frame | undefined>(KEY);

/** For a test: the context of a page whose header takes the action. */
export const frameActionContext = (frame = new Frame()) => new Map([[KEY, frame]]);
