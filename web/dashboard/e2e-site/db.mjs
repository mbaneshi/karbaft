// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Opens a conformance site's SQLite file (written by serve.mjs) to queue a
// draft changeset the way a person's draft or the agent would: the server
// re-simulates it on every read, so nothing here bypasses validation.

import { DatabaseSync } from 'node:sqlite';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export function queueThemeDraft(brand, id, theme) {
	const db = new DatabaseSync(join(tmpdir(), 'karb-site-e2e', brand, 'data', 'karb.db'));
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

// Puts a page's document in its row by hand: the block style keys `span`,
// `span_rows` and `stay` are drawn and no door writes them
// (docs/architecture/STORED_SHAPES.md). Safe to repeat.
export function storePageDoc(brand, slug, doc) {
	const db = new DatabaseSync(join(tmpdir(), 'karb-site-e2e', brand, 'data', 'karb.db'));
	try {
		db.exec('PRAGMA busy_timeout = 5000');
		const done = db
			.prepare(`UPDATE site_page SET data = json_set(data, '$.doc', json(?)) WHERE json_extract(data, '$.slug') = ?`)
			.run(JSON.stringify(doc), slug);
		if (Number(done.changes) !== 1) throw new Error(`no page ${slug}`);
	} finally {
		db.close();
	}
}

// A page holding what no door writes in this release (the look: shadow,
// sequence, connector, text fill, the new hover steps, the badge): made with a
// plain heading, then given its sections in the database. Safe to repeat, so
// every worker may call it.
export async function makeStoredPage(request, brand, site, slug, title, sections) {
	const plain = { sections: [{ blocks: [{ id: 'h', type: 'heading', props: { text: title, level: 1 } }] }] };
	const res = await request.post(`${site}/v1/entities/page`, { data: { data: { slug, title, published: true, doc: plain } } });
	if (!res.ok() && (await request.get(`${site}/${slug}`)).status() !== 200) throw new Error(await res.text());
	storePageDoc(brand, slug, { sections });
}
