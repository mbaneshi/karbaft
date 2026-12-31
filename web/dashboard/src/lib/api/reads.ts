/** A module's dashboard read by name (`GET /v1/reads/{name}`, `crates/server/src/api/views.rs`). */
import { request } from './core';

export const readPath = (name: string) => `/v1/reads/${encodeURIComponent(name)}`;
export const screenRead = <T>(name: string) => request<T>('GET', readPath(name));
