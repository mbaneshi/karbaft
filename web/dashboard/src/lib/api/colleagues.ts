import type { Proof } from './proof';
import { request } from './core';
import { runCommand } from './commands';

/**
 * The dashboard's own users («همکاران»). All of it is the owner's
 * (`staff:manage`); the server decides again on every call.
 */
export const PERM_STAFF = 'staff:manage';
export const OWNER_ROLE = 'admin';

export interface Colleague {
	id: string;
	username: string;
	phone: string | null;
	role: string;
	active: boolean;
}

export interface SignInLink {
	id: string;
	token: string;
}

/** Who gets the owner alerts now, and which of them are this person's. */
export interface Alerts {
	sms_phone: string | null;
	bale: boolean;
	theirs_sms: boolean;
	theirs_bale: boolean;
}

export interface AlertChange {
	sms_phone: string;
	stop_bale: boolean;
}

export const colleagues = () => runCommand<Colleague[]>('users.list', {});
export const addColleague = (input: { username: string; phone: string; role: string } & Proof) =>
	runCommand<SignInLink>('users.add', input);
export const setRole = (id: string, role: string, proof: Proof = {}) =>
	runCommand('users.set_role', { id, role, ...proof });
export const switchOn = (id: string, proof: Proof = {}) =>
	runCommand('users.set_active', { id, active: true, ...proof });
export const newSignInLink = (id: string, proof: Proof = {}) =>
	runCommand<SignInLink>('users.sign_in_link', { id, ...proof });

export const alertsOf = (id: string) => request<Alerts>('GET', `/v1/colleagues/${encodeURIComponent(id)}/alerts`);
export const switchOff = (id: string, alerts: AlertChange | null) =>
	request<{ alerts_changed: boolean }>('POST', `/v1/colleagues/${encodeURIComponent(id)}/off`, { alerts });
