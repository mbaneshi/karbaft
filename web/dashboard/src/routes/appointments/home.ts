import { COLLEAGUES as T } from '$lib/messages/colleagues';
import type { HomePlace } from '$lib/homePlaces';

export const places: HomePlace[] = [{ href: '/appointments', label: T.home.appointments, permission: 'booking:read', order: 40 }];
