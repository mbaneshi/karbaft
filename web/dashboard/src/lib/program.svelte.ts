/**
 * Which program answers this page. Every `/v1` answer carries a mark of it
 * (`x-karb-program`); a different mark than the first one heard means the
 * site was upgraded (or put back) under an open page. The first mark heard
 * again means the new program was taken back, and nothing has changed.
 */
export const program = $state({ changed: false });

let first: string | null = null;

export function heardFrom(mark: string | null | undefined) {
	if (!mark) return;
	if (first === null) first = mark;
	else program.changed = mark !== first;
}

/** For tests. */
export function forgetProgram() {
	first = null;
	program.changed = false;
}
