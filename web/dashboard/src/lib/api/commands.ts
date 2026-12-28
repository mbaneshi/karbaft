import { request, type CallOptions } from './core';

/** Runs a registered command (`POST /v1/commands/{name}`); the body is its input. */
export const runCommand = <T = Record<string, unknown>>(name: string, input: unknown, options?: CallOptions) =>
	request<T>('POST', `/v1/commands/${encodeURIComponent(name)}`, input, undefined, options);
