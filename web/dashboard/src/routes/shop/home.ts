import { COLLEAGUES as T } from '$lib/messages/colleagues';
import type { HomePlace } from '$lib/homePlaces';

export const places: HomePlace[] = [{ href: '/shop/orders', label: T.home.orders, permission: 'shop_order:read', order: 30 }];
