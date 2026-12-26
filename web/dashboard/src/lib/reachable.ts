/** For a test: what a pointer or the keyboard can still operate on a rendered screen, by name. */
export const reachable = (root: ParentNode = document.body): string[] =>
	[...root.querySelectorAll<HTMLElement>('button, input, select, textarea, [contenteditable="true"], [role="switch"], [role="checkbox"], [role="combobox"]')]
		.filter((e) => !e.matches(':disabled') && !e.closest('fieldset[disabled]'))
		.map((e) => (e.getAttribute('aria-label') || e.textContent || e.id).trim())
		// The screen's own help card is closed here; that changes nothing on the site.
		.filter((name) => name !== 'فهمیدم');
