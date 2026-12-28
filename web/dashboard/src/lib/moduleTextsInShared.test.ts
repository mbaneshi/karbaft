import { describe, expect, it } from 'vitest';
import { REGISTRY } from './i18n';
import BASELINE from './messages/moduleTextsInShared.json';
import ENTITIES from './messages/fixtures/module-entities.json';
import { GUIDES as EN_GUIDES } from './messages/en/guides';
import { MODULES as EN_MODULES } from './messages/en/modules';
import { USAGE as EN_USAGE } from './messages/en/usage';

/**
 * The words of one module that still sit in files every module shares. A new module brings its own
 * (routes/<module>/texts.ts, found by lib/moduleTexts.ts); this number may only fall, as each module is
 * moved. It counts what can be counted exactly:
 *   about / needs / features: keys that are module ids in the shared modules and usage files;
 *   guides: guide entries whose address is a module's screen or a module's record type;
 *   wholeFiles: the English texts of the message files that are one module's (read by its screens only).
 * Not counted here, only estimated by the measurement of 28 December (a search of the crates for each
 * Persian string): the module-owned server names, 732 of 1,507 then, 595 after crm's.
 */
const manifests = import.meta.glob('../../../../crates/**/module.toml', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const MODULE_IDS = new Set(
	Object.values(manifests)
		.map((t) => /^id\s*=\s*"([^"]+)"/m.exec(t)?.[1])
		.filter((id): id is string => !!id && id !== 'site')
);
const ENTITY_OWNER = new Map<string, string>(
	Object.entries(ENTITIES).flatMap(([m, types]) => (Array.isArray(types) ? types.map((t) => [t, m] as [string, string]) : []))
);
/** The route folders that are one module's screens. */
const FOLDER_OWNER: Record<string, string> = { appointments: 'appointments', crm: 'crm', sales: 'crm', shop: 'shop', studio: 'studio', fleet: 'fleet', charges: 'charges', mcp: 'mcp', content: 'content' };
/** The message files that are one module's. */
const WHOLE_FILES: Record<string, string> = { 'lib/messages/charges.ts': 'charges', 'lib/messages/mcp.ts': 'mcp', 'lib/messages/fleet.ts': 'fleet' };

await Promise.all(Object.keys(WHOLE_FILES).map((f) => import(/* @vite-ignore */ `./messages/${f.split('/')[2]}`).catch(() => undefined)));

const isTree = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const leafCount = (v: unknown): number => (isTree(v) ? Object.values(v).reduce<number>((n, x) => n + leafCount(x), 0) : 1);

function counts() {
	const guideOwner = (path: string) => {
		const seg = path.split('/').filter(Boolean);
		return seg[0] === 'e' ? ENTITY_OWNER.get(seg[1]) : FOLDER_OWNER[seg[0]];
	};
	const wholeFiles = REGISTRY.filter((r) => r.file in WHOLE_FILES).reduce((n, r) => n + leafCount(r.en), 0);
	return {
		about: Object.keys(EN_MODULES.about).filter((k) => MODULE_IDS.has(k)).length,
		needs: Object.keys(EN_MODULES.needs).filter((k) => MODULE_IDS.has(k)).length,
		features: Object.keys(EN_USAGE.features).filter((k) => MODULE_IDS.has(k)).length,
		guides: Object.keys(EN_GUIDES).filter((p) => guideOwner(p)).length,
		wholeFiles
	};
}

describe('the words of one module in files every module shares only fall', () => {
	const now = counts();
	for (const kind of ['about', 'needs', 'features', 'guides', 'wholeFiles'] as const) {
		it(`${kind}: ${now[kind]} now, at most ${BASELINE[kind]}`, () => {
			expect(now[kind], `${kind}: a module's words belong in routes/<module>/texts.ts (see lib/moduleTexts.ts); lower ${kind} in moduleTextsInShared.json after moving some`).toBeLessThanOrEqual(BASELINE[kind]);
		});
	}
});
