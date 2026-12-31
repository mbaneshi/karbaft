/**
 * Signing in again over the page, so that what was typed is not lost. Nothing
 * of the page is stored anywhere: it stays in the open tab as it is.
 */
export const signInAgain = $state({
	open: false,
	sub: '',
	/** Set by a screen that saves by itself: what tries again once the same person is back. */
	self: null as null | (() => unknown)
});

/** Kept over the reload that another person's sign-in forces, to say why. */
export const OTHER_ACCOUNT = 'karb.otherAccount';
