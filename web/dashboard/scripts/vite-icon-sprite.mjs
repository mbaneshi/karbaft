// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
// The icon sprite lives with the public theme (`themes/default/static/`) and
// the binary serves it at `/static/icons.svg` for the site and the dashboard
// alike. The Vite dev and preview servers serve the same file at that path.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const FILE = fileURLToPath(new URL('../../../themes/default/static/icons.svg', import.meta.url));

export function iconSprite() {
	const serve = (req, res, next) => {
		if (req.url?.split('?')[0] !== '/static/icons.svg') return next();
		res.setHeader('Content-Type', 'image/svg+xml');
		res.end(readFileSync(FILE));
	};
	return {
		name: 'ground-icon-sprite',
		configureServer: (server) => void server.middlewares.use(serve),
		configurePreviewServer: (server) => void server.middlewares.use(serve)
	};
}
