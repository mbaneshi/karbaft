import { request } from './core';
import type { ModuleInfo } from '$lib/types';

export const modules = () => request<ModuleInfo[]>('GET', '/v1/modules');
