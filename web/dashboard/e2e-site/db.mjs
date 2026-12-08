// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Opens a conformance site's SQLite file (written by serve.mjs) to queue a
// draft changeset the way a person's draft or the agent would: the server
// re-simulates it on every read, so nothing here bypasses validation.

import { DatabaseSync } from 'node:sqlite';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export function queueThemeDraft(brand, id, theme) {
	const db = new DatabaseSync(join(tmpdir(), 'ground-site-e2e', brand, 'data', 'ground.db'));
	try {
		db.exec('PRAGMA busy_timeout = 5000');
		const row = db.prepare(`SELECT version FROM settings WHERE "group" = 'theme'`).get();
		const version = row ? Number(row.version) : 0;
		const page = db.prepare(`SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'home'`).get();
		const ops = [{ command: 'settings.update', input: { group: 'theme', value: theme, version } }];
		db.prepare(
			`INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id, created_at)
			 VALUES (?, 'proposed', ?, ?, ?, 'agent:e2e', NULL, ?)`
		).run(id, 'رنگ تأکید تازه', JSON.stringify(ops), JSON.stringify({ 'settings:theme': version }), new Date().toISOString());
		return { pageId: String(page.id) };
	} finally {
		db.close();
	}
}
