import { codeDigits } from '$lib/phone';

/** What the server asks for before a new chat link or management rights. */
export type Proof = { password?: string; current_code?: string };

/** The password, else the code, else nothing: an ordinary act sends neither. */
export function proofOf(password: string, code: string): Proof {
	if (password) return { password };
	const current_code = codeDigits(code);
	return current_code ? { current_code } : {};
}
