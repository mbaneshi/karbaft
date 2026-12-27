// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
// The icon sprite lives with the public theme (`themes/default/static/`) and
// the binary serves it at `/static/icons.svg` (and `icons-more.svg`) for the site and the dashboard
// alike. The Vite dev and preview servers serve the same file at that path.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const DIR = '../../../themes/default/static';

export function iconSprite() {
	const serve = (req, res, next) => {
		const file = /^\/static\/(icons(?:-more)?\.svg)$/.exec(req.url?.split('?')[0] ?? '')?.[1];
		if (!file) return next();
		res.setHeader('Content-Type', 'image/svg+xml');
		res.end(readFileSync(fileURLToPath(new URL(`${DIR}/${file}`, import.meta.url))));
	};
	return {
		name: 'karb-icon-sprite',
		configureServer: (server) => void server.middlewares.use(serve),
		configurePreviewServer: (server) => void server.middlewares.use(serve)
	};
}
