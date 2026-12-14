import { request } from './core';

export interface Me {
	sub: string;
	username: string;
	perms: string[];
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
