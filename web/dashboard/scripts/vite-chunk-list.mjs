// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
import { mkdirSync, writeFileSync } from 'node:fs';

/**
 * Writes which source files each script of the built program holds, so that
 * the size test can say what brought the weight. Beside the build's own
 * working files, not in what the server ships.
 */
export function chunkList() {
	return {
		name: 'karb-chunk-list',
		apply: 'build',
		writeBundle(options, bundle) {
			if (!options.dir?.includes('client')) return;
			const list = {};
			for (const [file, part] of Object.entries(bundle)) {
				if (part.type !== 'chunk') continue;
				list[file] = part.moduleIds.map((id) => id.replace(/^.*\/(node_modules|src)\//, '$1/'));
			}
			mkdirSync('.svelte-kit', { recursive: true });
			writeFileSync('.svelte-kit/chunks.json', JSON.stringify(list));
		}
	};
}
