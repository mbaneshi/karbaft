// An open dashboard after a deploy. SvelteKit reads version.json when a page's
// code no longer loads, and loads the page in full when the name changed.
// Planted fault: the new build carries the old name, and nothing reloads.
const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require(require.resolve('playwright', { paths: [process.cwd(), '/opt/node22/lib/node_modules'] }));

const work = process.argv[2];
let served = 'old';
const types = { '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.html': 'text/html' };
const server = http.createServer((req, res) => {
	const url = new URL(req.url, 'http://x').pathname;
	if (!url.startsWith('/admin')) return res.writeHead(401, { 'content-type': 'application/json' }).end('{}');
	let file = path.join(work, served, url.slice('/admin'.length));
	const missing = !fs.existsSync(file) || fs.statSync(file).isDirectory();
	if (missing && url.startsWith('/admin/_app/')) return res.writeHead(404).end();
	if (missing) file = path.join(work, served, 'index.html');
	res.writeHead(200, { 'content-type': types[path.extname(file)] || 'application/octet-stream', 'cache-control': 'no-store' });
	res.end(fs.readFileSync(file));
});

/** Opens the old build, deploys `next`, follows a link: was the page loaded again? */
async function reloaded(browser, next) {
	served = 'old';
	const page = await browser.newPage();
	const base = `http://127.0.0.1:${server.address().port}`;
	await page.goto(`${base}/admin/login`, { waitUntil: 'networkidle' });
	await page.evaluate(() => (window.stayed = true));
	served = next;
	await page.evaluate(() => {
		const a = Object.assign(document.createElement('a'), { href: '/admin/wallet', textContent: 'go' });
		document.body.append(a);
		a.click();
	});
	await page.waitForTimeout(3000);
	const stayed = await page.evaluate(() => window.stayed === true).catch(() => false);
	await page.close();
	return !stayed;
}

server.listen(0, '127.0.0.1', async () => {
	const browser = await chromium.launch();
	let failed = 0;
	const check = (name, ok) => { console.log(`${ok ? 'PASS' : 'FAIL'}: ${name}`); failed += ok ? 0 : 1; };
	check('after a deploy of another build, the open dashboard loads in full', await reloaded(browser, 'new'));
	check('planted: the new build under the old name is not noticed', !(await reloaded(browser, 'unnamed-new')));
	await browser.close();
	server.close();
	process.exit(failed ? 1 : 0);
});
