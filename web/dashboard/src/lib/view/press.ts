import { request } from '$lib/api/core';
import type { Row } from '$lib/api/daftar';

/** What a `view-action` says to run: a command, on the row it stands on. */
export interface Press {
	command: string;
	input: { id: '{{item.id}}'; version?: '{{item.version}}' };
}

/** What the person is asked before it runs: the work's own name, never the document's label. */
export interface PressWords {
	name: () => string;
	after: () => string;
	yes: () => string;
	/** What tells this row from the others, where its title alone does not; never cut short. */
	about?: (cells: Row['cells']) => string;
}

/** The closed list: a command that is on no page's list has no button. */
export function gather(files: Record<string, Record<string, PressWords>>): Record<string, PressWords> {
	const all: Record<string, PressWords> = {};
	for (const [file, list] of Object.entries(files))
		for (const [command, words] of Object.entries(list)) {
			if (command in all) throw new Error(`${file}: ${command} has a line already`);
			all[command] = words;
		}
	return all;
}

export const PRESS = gather(import.meta.glob<Record<string, PressWords>>('/src/routes/**/press.ts', { eager: true, import: 'PRESS' }));

/** The commands this person may run here: none of a module that is locked or off. */
export const served = () => request<{ name: string }[]>('GET', '/v1/commands').then((l) => new Set(l.map((c) => c.name)));

export const inputOf = (press: Press, row: { key: string; version: number | null }) =>
	press.input.version ? { id: row.key, version: row.version } : { id: row.key };
