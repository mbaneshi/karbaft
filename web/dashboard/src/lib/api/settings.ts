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
