/**
 * The countries the program has a map of, by ISO 3166-1 code: the one list. A site
 * of another country shows the world alone. A new map is one line here.
 */
import type { Component } from 'svelte';
import { BAZDID } from '$lib/messages/bazdid';

export interface InsideMap {
	/** The tab's name. */
	label: string;
	description: string;
	/** When no number came from inside. */
	none: string;
	load(): Promise<{ default: Component<any> }>;
}

/** The world's own map. */
export const world = (): Promise<{ default: Component<any> }> => import('$lib/components/data/WorldMap.svelte');

export const reload = () => location.reload();

export const INSIDE: Record<string, InsideMap> = {
	IR: { label: BAZDID.mapIran, description: BAZDID.mapDesc, none: BAZDID.mapIranNone, load: () => import('$lib/components/data/IranMap.svelte') }
};
