import { COLLEAGUES as T } from '$lib/messages/colleagues';
import type { HomePlace } from '$lib/homePlaces';

export const places: HomePlace[] = [
	{ href: '/e/page', label: T.home.pages, permission: 'page:read', order: 50 },
	{ href: '/e/post', label: T.home.posts, permission: 'post:read', order: 60 }
];
