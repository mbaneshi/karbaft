import { request } from './core';

export interface AnalyticsReport {
	days: number;
	total: number;
	per_day: { day: string; views: number }[];
	top_pages: { path: string; views: number }[];
	top_referrers: { host: string; views: number }[];
	dropped: number;
}
export const analytics = (days: 7 | 30 | 90) =>
	request<AnalyticsReport>('GET', `/v1/analytics?days=${days}`);
