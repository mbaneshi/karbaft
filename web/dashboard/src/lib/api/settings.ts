import { request } from './core';
import type { Group } from '$lib/types';

export const schema = () => request<{ groups: Group[] }>('GET', '/v1/schema');
export const getSettings = (group: string) =>
	request<{ value: Record<string, unknown>; version: number }>(
		'GET',
		`/v1/settings/${encodeURIComponent(group)}`
	);
export const putSettings = (group: string, value: Record<string, unknown>, version: number) =>
	request<{ version: number }>('PUT', `/v1/settings/${encodeURIComponent(group)}`, {
		value,
		version
	});

/** Tokens per colour mode and the mode-independent ones, as `POST /v1/theme/derive` returns them. */
export interface DerivedTheme {
	ok: true;
	derivation_version: number;
	modes: { light: Record<string, string>; dark: Record<string, string> };
	statics: Record<string, string>;
	verdict: { pass: boolean; adjusted: number };
}

/** A colour that cannot serve its role: which field, against what, and the nearest passing colour. */
export interface ThemeRefusal {
	ok: false;
	refusal: { field: string; scope: string; text: string; surface: string; ratio: number; min: number; suggestion: string; message: string };
}

/** The live verdict for an unsaved theme; writes nothing (needs `settings:write`). */
export const deriveTheme = (value: Record<string, unknown>, signal?: AbortSignal) =>
	request<DerivedTheme | ThemeRefusal>('POST', '/v1/theme/derive', value, signal);
