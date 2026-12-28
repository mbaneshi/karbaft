import { COLLEAGUES as T } from '$lib/messages/colleagues';
import type { HomePlace } from '$lib/homePlaces';

export const places: HomePlace[] = [{ href: '/files', label: T.home.files, permission: 'storage:read', order: 70 }];
