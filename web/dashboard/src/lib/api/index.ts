/**
 * The API client's shared core. Calls live per feature in `$lib/api/<feature>`
 * (registry seam, W0): a new screen adds its own `api/<feature>.ts` built on
 * `request` and imports from it directly; this index never changes.
 */
export { NETWORK_ERROR, Problem, request } from './core';
