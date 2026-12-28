import { COLLEAGUES as T } from '$lib/messages/colleagues';
import type { HomePlace } from '$lib/homePlaces';

export const places: HomePlace[] = [{ href: '/e/lead', label: T.home.requests, permission: 'lead:read', order: 20 }];
