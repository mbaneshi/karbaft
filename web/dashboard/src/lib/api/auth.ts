import { request } from './core';

export interface Me {
	sub: string;
	username: string;
	perms: string[];
	/** The verified phone as a hint (`•••4567`), or null. */
	phone?: string | null;
}

/** The answer to every accepted code request, whether or not the number has an account. */
export interface CodeSent {
	sent: boolean;
	resend_after: number;
	ttl: number;
}

export const login = (username: string, password: string) =>
	request<void>('POST', '/v1/auth/login', { username, password });
export const logout = () => request<void>('POST', '/v1/auth/logout');
export const me = () => request<Me>('GET', '/v1/auth/me');
export const changePassword = (current: string, next: string) =>
	request<void>('POST', '/v1/auth/password', { current, new: next });
export const revokeSessions = () =>
	request<{ revoked: number }>('POST', '/v1/auth/sessions/revoke');
/** #201: the new owner's one-time setup link sets the first password and signs in. */
export const setupPassword = (token: string, password: string) =>
	request<{ username: string }>('POST', '/v1/auth/setup', { token, password });
/** What the sign-in screen may offer: `code` is false where the site cannot send one. */
export const signInMethods = () => request<{ code: boolean }>('GET', '/v1/auth/methods');
/** #192: a sign-in code to a phone (by SMS, and Bale when linked). */
export const requestCode = (phone: string) => request<CodeSent>('POST', '/v1/auth/code', { phone });
/** #192: signs in with the code; an operator also sends the password. */
export const verifyCode = (phone: string, code: string, password?: string) =>
	request<void>('POST', '/v1/auth/code/verify', password === undefined ? { phone, code } : { phone, code, password });
/** What shows that the account is the user's own: the password, or a code from the current phone. */
export type PhoneProof = { password: string } | { current_code: string };
/** #192: a code to the phone the account has now. */
export const requestCurrentPhoneCode = () => request<CodeSent>('POST', '/v1/auth/phone/current');
/** #192: a code to a phone the signed-in user wants to add. */
export const requestPhoneCode = (phone: string, proof: PhoneProof) =>
	request<CodeSent>('POST', '/v1/auth/phone', { phone, ...proof });
/** #192: the code makes the phone the user's. */
export const verifyPhone = (phone: string, code: string) =>
	request<void>('POST', '/v1/auth/phone/verify', { phone, code });
