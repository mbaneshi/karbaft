#!/usr/bin/env node
// The font and video measures of one page, in a real browser. A finding either
// refuses the page or warns; each names the measure, the value found, the
// limit, the nearest value that passes and what to change. See limits.mjs.
//
//   node scripts/ui-measures/measure.mjs [--before <url>] <url> [<url> ...]
//
// --before is the same page as it was: what it already had is not reported.
// Exit 0: no page is refused. Exit 1: a page is refused. Exit 2: not measured.
//
// Nothing is decoded: whether a video plays is simulated from the page's
// calls to play() and pause() and from `autoplay`.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { characters } from './font-file.mjs';
import { LIMITS as L, MEASURES } from './limits.mjs';
import { video as readVideo } from './video-file.mjs';

const FALLBACK = readFileSync(new URL('../../themes/default/static/vazirmatn.woff2', import.meta.url));
const PARAGRAPH = 'کسب‌وکار کوچک با یک سایت خوب دیده می‌شود؛ مشتری ساعت کار، نشانی و راه تماس را زود پیدا می‌کند.';

export function browserType() {
	const require = createRequire(new URL('../../web/dashboard/package.json', import.meta.url));
	try {
		return require('@playwright/test').chromium;
	} catch {
		return require('playwright').chromium;
	}
}

const kib = (n) => `${(n / 1024).toFixed(1)} KiB`;

// Runs in the page before its scripts: keeps the playing state itself, so that
// a toggle button behaves the same whether or not the browser has the codec.
function watchPlayback() {
	window.__played = [];
	window.__paused = [];
	const state = new WeakMap();
	const self = (v) => v.hasAttribute('autoplay') && v.currentSrc !== '';
	const playing = (v) => state.get(v) ?? self(v);
	Object.defineProperty(HTMLMediaElement.prototype, 'paused', { get() { return !playing(this); } });
	HTMLMediaElement.prototype.play = function () {
		window.__played.push({ index: [...document.querySelectorAll('video')].indexOf(this), muted: this.muted });
		state.set(this, true);
		return Promise.resolve();
	};
	HTMLMediaElement.prototype.pause = function () {
		window.__paused.push([...document.querySelectorAll('video')].indexOf(this));
		state.set(this, false);
	};
}

export async function measurePage(browser, url, { before } = {}) {
	const found = await findings(browser, url);
	if (!before) return found;
	const had = new Set((await findings(browser, before)).map((f) => `${f.measure}|${f.found}`));
	return found.filter((f) => !had.has(`${f.measure}|${f.found}`));
}

async function findings(browser, url) {
	const refusals = [];
	const refuse = (measure, found, limit, passes, change) => {
		const rule = MEASURES[measure];
		const item = { measure, level: rule.level, found: String(found), limit: `${limit.text ?? limit.value} (${limit.from})`, passes, change };
		if (!refusals.some((r) => r.measure === measure && r.found === item.found)) refusals.push(item);
	};
	const here = new URL(url).origin;
	const foreign = (u) => /^https?:/.test(u) && new URL(u).origin !== here;

	const context = await browser.newContext({ viewport: { width: L.narrowWidth.value, height: 740 }, reducedMotion: 'no-preference' });
	try {
		const page = await context.newPage();
		await page.addInitScript(watchPlayback);
		const fonts = new Map(), scripts = [], media = new Set(), sizes = new Map(), pending = [];
		let measuring = false;
		page.on('request', (r) => {
			if (measuring) return;
			const type = r.resourceType();
			const isVideo = type === 'media' || /\.(mp4|webm|mov)(\?|$)/i.test(r.url());
			if (isVideo) media.add(r.url());
			if ((type === 'font' || isVideo) && foreign(r.url()))
				refuse(isVideo ? 'video source' : 'font source', new URL(r.url()).host, { text: 'the site itself only', from: L.otherHosts.from },
					'0 files from other hosts', 'serve this file from the site');
		});
		page.on('response', (r) => {
			if (measuring) return;
			const type = r.request().resourceType();
			if (!['font', 'script', 'image'].includes(type)) return;
			pending.push(
				r.body().then(
					(body) => {
						sizes.set(r.url(), body.length);
						if (type === 'font') fonts.set(r.url(), body);
						if (type === 'script') scripts.push(body);
					},
					() => {
						if (type === 'font') refuse('font load', `${r.url()} did not arrive`, { text: 'every font loads', from: L.otherHosts.from }, 'the file answers', 'fix the address');
					}
				)
			);
		});
		const answer = await page.goto(url, { waitUntil: 'networkidle' });
		if (answer && !answer.ok()) throw new Error(`${url} answered ${answer.status()}`);
		await page.evaluate(() => document.fonts.ready);
		await page.waitForTimeout(300);
		await Promise.all(pending);

		measuring = true;

		// Fonts.
		let total = 0, beside = 0;
		for (const [at, body] of fonts) {
			const name = new URL(at).pathname;
			total += body.length;
			if (!body.equals(FALLBACK)) beside++;
			if (body.length > L.fontFileBytes.value)
				refuse('font weight', `${name} is ${kib(body.length)}`, { text: `${kib(L.fontFileBytes.value)} a file`, from: L.fontFileBytes.from }, kib(L.fontFileBytes.value), 'subset the file to the letters the site writes');
			let has;
			try {
				has = characters(body);
			} catch (e) {
				refuse('font load', `${name} cannot be read (${e.message})`, { text: 'a readable font file', from: L.fontLetters.from }, 'a WOFF2 or TrueType file', 'export the face again');
				continue;
			}
			const missing = [...L.fontLetters.value].filter((c) => !has.has(c.codePointAt(0)));
			if (missing.length)
				refuse('font letters', `${name} lacks ${missing.join(' ')}`, { text: 'Persian letters and digits, Portuguese accents', from: L.fontLetters.from },
					`all of ${missing.join(' ')} present`, 'use a face that has them, or add them to the subset');
		}
		if (total > L.fontPageBytes.value)
			refuse('font weight', `${kib(total)} on a first view`, { text: kib(L.fontPageBytes.value), from: L.fontPageBytes.from }, kib(L.fontPageBytes.value), 'load fewer or smaller faces on this page');
		if (beside > L.facesBesideFallback.value)
			refuse('font weight', `${beside} faces beside Vazirmatn`, L.facesBesideFallback, `${L.facesBesideFallback.value} faces`, 'use a type pair with fewer faces');

		const others = [...fonts].filter(([, body]) => !body.equals(FALLBACK)).map(([at]) => at);
		if (others.length) {
			// Each face is loaded afresh with the page's size-adjust, so that what is
			// measured never depends on whether the page had already swapped to it.
			const widths = await page.evaluate(
				async ({ ref, text, fetched }) => {
					const rules = [];
					const read = (list, sheet) => {
						for (const rule of list) {
							if (rule instanceof CSSFontFaceRule) {
								const src = rule.style.getPropertyValue('src').match(/url\(["']?([^"')]+)/)?.[1];
								if (src) rules.push({ url: new URL(src, sheet.href ?? location.href).href, family: rule.style.getPropertyValue('font-family').replace(/["']/g, ''), sizeAdjust: rule.style.getPropertyValue('size-adjust') || '100%' });
							} else if (rule.cssRules) read(rule.cssRules, sheet);
						}
					};
					for (const sheet of document.styleSheets) read(sheet.cssRules, sheet);
					const width = async (name, source, descriptors) => {
						document.fonts.add(await new FontFace(name, source, descriptors).load());
						const span = document.createElement('span');
						span.textContent = text;
						span.style.cssText = `position:absolute;visibility:hidden;white-space:nowrap;font:32px ${name}`;
						document.body.append(span);
						const w = span.getBoundingClientRect().width;
						span.remove();
						return w;
					};
					const base = await width('karb-measure-ref', `url(data:font/woff2;base64,${ref})`);
					const out = [];
					for (const [i, r] of rules.filter((r) => fetched.includes(r.url)).entries()) {
						const w = await width(`karb-measure-${i}`, `url("${r.url}")`, { sizeAdjust: r.sizeAdjust }).catch(() => null);
						if (w !== null) out.push({ family: r.family, off: w / base - 1, adjust: parseFloat(r.sizeAdjust) });
					}
					return out;
				},
				{ ref: FALLBACK.toString('base64'), text: PARAGRAPH, fetched: others }
			);
			for (const w of widths) {
				const max = L.fontWidthOff.value;
				if (Math.abs(w.off) <= max) continue;
				// The edge of the allowed band on the side the face is on, rounded inwards.
				const edge = (w.adjust * (1 + Math.sign(w.off) * max)) / (1 + w.off);
				const nearest = `size-adjust ${w.off > 0 ? Math.floor(edge) : Math.ceil(edge)}%`;
				refuse('font fit', `${w.family} is ${(w.off * 100).toFixed(0)} % against Vazirmatn`, { text: `within ±${max * 100} %`, from: L.fontWidthOff.from },
					nearest, `set ${nearest} on its @font-face`);
			}
		}

		// Both: a narrow screen.
		const wide = await page.evaluate(() => document.documentElement.scrollWidth);
		if (wide > L.narrowWidth.value)
			refuse('narrow screen', `${wide} px wide`, { text: `${L.narrowWidth.value} px`, from: L.narrowWidth.from }, `${L.narrowWidth.value} px wide`, 'let the widest element shrink or wrap');

		await videoMeasures(context, page, { refuse, media, sizes, scripts, url });
		await stillUnderReducedMotion(browser, url, refuse);

		if (fonts.size) {
			const shift = await lateFonts(context, url);
			if (shift > L.layoutShift.value)
				refuse('font jump on swap', shift.toFixed(3), L.layoutShift, `a shift of ${L.layoutShift.value}`, 'give the fallback the same metrics (size-adjust, line-height) or preload the face');
		}
	} finally {
		await context.close();
	}
	return refusals;
}

const readVideos = () =>
	[...document.querySelectorAll('video')].map((v) => ({
		sources: [v.getAttribute('src'), ...[...v.querySelectorAll('source')].map((s) => s.getAttribute('src'))].filter(Boolean).map((s) => new URL(s, location.href).href),
		poster: v.getAttribute('poster') && new URL(v.getAttribute('poster'), location.href).href,
		autoplay: v.hasAttribute('autoplay') && v.currentSrc !== '', muted: v.hasAttribute('muted') || v.muted, loop: v.loop,
		controls: v.hasAttribute('controls'), reachable: v.getAttribute('tabindex') !== '-1'
	}));

// The controls a keyboard reaches that pause each video. Every button reached by
// Tab is pressed; one counts only if it has an accessible name and the press
// (or, for a video that was still, the second press) calls pause() on it.
async function stopButtons(page) {
	const stops = new Map();
	for (let i = 0; i < 60; i++) {
		await page.keyboard.press('Tab');
		const button = await page.evaluateHandle(() => {
			const el = document.activeElement;
			const is = el && el.matches('button, [role=button], input[type=button]') && !(el.form && el.type === 'submit');
			return is ? el : null;
		});
		const el = button.asElement();
		if (!el) continue;
		const name = /"[^"]+"/.test(await page.locator(':focus').ariaSnapshot());
		for (const key of ['Enter', 'Space']) {
			const from = await page.evaluate(() => [window.__paused.length, window.__played.length]);
			await page.keyboard.press(key);
			const after = await page.evaluate(([p, q]) => ({ paused: window.__paused.slice(p), played: window.__played.slice(q) }), from);
			if (!after.paused.length && after.played.length) {
				await page.keyboard.press(key);
				after.paused = await page.evaluate((p) => window.__paused.slice(p), from[0]);
			}
			for (const index of after.paused) stops.set(index, { name: name || stops.get(index)?.name });
			if (after.paused.length) break;
		}
	}
	return stops;
}

async function videoMeasures(context, page, { refuse, media, sizes, scripts, url }) {
	const videos = await page.evaluate(readVideos);
	if (!videos.length) return;
	const played = await page.evaluate(() => window.__played.slice());
	const bytesOf = new Map();
	const rule = (from, text) => ({ text, from: from.from });
	for (const at of new Set([...videos.flatMap((v) => v.sources), ...media])) {
		const res = await context.request.get(at).catch(() => null);
		if (res?.ok()) bytesOf.set(at, await res.body());
		else refuse('video format', `${at} did not arrive`, rule(L.videoCodecs, 'every video loads'), 'the file answers', 'fix the address');
	}
	for (const at of media)
		refuse('video weight before play', `${new URL(at).pathname} fetched with the page (${kib(bytesOf.get(at)?.length ?? 0)})`,
			rule(L.videoBytesBeforePlay, 'no video bytes'), '0 bytes before a press', 'set preload="none" and start on a press');

	// Text first: pressing buttons below may change what is on the page.
	for (const t of await page.evaluate(textOverVideo)) {
		const need = `${L.textContrast.value}:1`;
		if (t.covered) refuse('video covers', `"${t.text}" is behind the video`, rule(L.textContrast, 'no text or button under a video'), 'the whole of it in front', 'move the video or the text');
		else if (t.ratio === null)
			refuse('video text over frames', `"${t.text}" lies on the video with no opaque layer`, rule(L.textContrast, need), `an opaque layer at ${need}`,
				'put an opaque background behind the text');
		else if (t.ratio < L.textContrast.value)
			refuse('video text contrast', `"${t.text}" is ${t.ratio.toFixed(2)}:1`, rule(L.textContrast, need), need, 'darken the layer or lighten the text');
	}

	const stops = await stopButtons(page);
	const pressed = await page.evaluate((n) => window.__played.slice(n), played.length);
	for (const [index, v] of videos.entries()) {
		let seconds = null;
		for (const at of v.sources) {
			if (new URL(at).origin !== new URL(url).origin)
				refuse('video source', new URL(at).host, rule(L.otherHosts, 'the site itself only'), '0 files from other hosts', 'serve this file from the site');
			const body = bytesOf.get(at);
			if (!body) continue;
			const name = new URL(at).pathname, f = readVideo(body);
			if (!f.mp4 || !f.seconds || !f.codecs.length) {
				refuse('video format', `${name} is not a readable MP4`, L.videoCodecs, 'MP4 with avc1 and mp4a', 'export as MP4 with H.264 and AAC');
				continue;
			}
			seconds = f.seconds;
			const other = f.codecs.filter((c) => !L.videoCodecs.value.includes(c));
			if (other.length) refuse('video format', `${name} uses ${other.join(', ')}`, rule(L.videoCodecs, 'H.264 (avc1) and AAC (mp4a)'), 'avc1 and mp4a', 'export again with those');
			const rate = (f.bytes * 8) / f.seconds, top = L.videoBitsPerSecond.value;
			if (rate > top)
				refuse('video bit rate', `${name} is ${(rate / 1e6).toFixed(2)} Mbit/s`, rule(L.videoBitsPerSecond, `${top / 1e6} Mbit/s`),
					`${top / 1e6} Mbit/s (${kib((top * f.seconds) / 8)} at this length)`, 'export at a lower bit rate');
			const loop = v.loop && v.muted;
			const max = loop ? L.videoLoopBytes : L.videoFileBytes;
			if (f.bytes > max.value)
				refuse('video size', `${name} is ${kib(f.bytes)}`, rule(max, `${kib(max.value)}${loop ? ' for a silent loop' : ''}`), kib(max.value), 'shorten the clip or lower its bit rate');
		}

		const what = v.sources[0] ? new URL(v.sources[0]).pathname : `video ${index + 1}`;
		const selfStarted = v.autoplay || played.some((p) => p.index === index);
		if ((v.autoplay && !v.muted) || played.some((p) => p.index === index && !p.muted))
			refuse('video sound', `${what} can sound without a press`, rule(L.stopNeededAfterSeconds, 'no sound without a press'), 'muted, or started by a press', 'add muted');
		const stop = stops.get(index);
		if (stop && !stop.name && !v.controls)
			refuse('video keyboard', `${what}: its button has no accessible name`, rule(L.stopNeededAfterSeconds, 'a named button'), 'a button with a name', 'give the button text or aria-label');
		const operable = (v.controls && v.reachable) || Boolean(stop?.name);
		if (v.loop && selfStarted && !operable)
			refuse('video endless motion', `${what} loops with no stop a keyboard reaches`, rule(L.stopNeededAfterSeconds, 'endless motion can be stopped'),
				'the controls attribute, or a named button that pauses it', 'add one of them');
		else if (!v.loop && selfStarted && !operable && seconds > L.stopNeededAfterSeconds.value)
			refuse('video long motion', `${what} runs ${seconds} s with no stop`, rule(L.stopNeededAfterSeconds, `a stop beyond ${L.stopNeededAfterSeconds.value} s`),
				`${L.stopNeededAfterSeconds.value} s`, 'add controls');
		else if (!selfStarted && !operable && !pressed.some((p) => p.index === index))
			refuse('video keyboard', `${what} cannot be started by a keyboard`, rule(L.stopNeededAfterSeconds, 'every video can be operated'),
				'the controls attribute, or a named button', 'add one of them');
		if (v.poster && (sizes.get(v.poster) ?? 0) > L.posterBytes.value)
			refuse('video weight before play', `poster is ${kib(sizes.get(v.poster))}`, rule(L.posterBytes, kib(L.posterBytes.value)), kib(L.posterBytes.value), 'make the poster smaller');
	}

	const inline = await page.evaluate(() =>
		[...document.querySelectorAll('script:not([src])')].filter((s) => !s.type || /javascript|module/.test(s.type)).map((s) => s.textContent)
	);
	const all = Buffer.concat([...scripts, ...inline.map((s) => Buffer.from(s))]);
	const zipped = all.length ? gzipSync(all).length : 0;
	if (zipped > L.scriptGzipBytes.value)
		refuse('video script', `${zipped} B gzipped, all script on the page`, { text: `${L.scriptGzipBytes.value} B`, from: L.scriptGzipBytes.from },
			`${L.scriptGzipBytes.value} B`, "use the browser's own video controls");
}

// The same page for a visitor who asked for reduced motion: every video stands still.
async function stillUnderReducedMotion(browser, url, refuse) {
	const context = await browser.newContext({ viewport: { width: L.narrowWidth.value, height: 740 }, reducedMotion: 'reduce' });
	try {
		const page = await context.newPage();
		await page.addInitScript(watchPlayback);
		await page.goto(url, { waitUntil: 'networkidle' });
		await page.waitForTimeout(300);
		const moving = await page.evaluate(() => [...document.querySelectorAll('video')].map((v, i) => [i, !v.paused, v.currentSrc]).filter(([, on]) => on));
		for (const [index, , src] of moving)
			refuse('video reduced motion', `${src ? new URL(src).pathname : `video ${index + 1}`} moves by itself`, { text: 'a still picture', from: L.stopNeededAfterSeconds.from },
				'a poster until a press', 'start it only where motion is not reduced');
	} finally {
		await context.close();
	}
}

// Runs in the page: every text drawn over a video, with its contrast against
// the opaque layer between it and the video, or null where there is none.
function textOverVideo() {
	const rgba = (s) => (s.match(/[\d.]+/g) ?? []).map(Number);
	const light = ([r, g, b]) => [r, g, b].map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
	const out = [];
	for (const video of document.querySelectorAll('video')) {
		const box = video.getBoundingClientRect();
		for (const el of document.querySelectorAll('body *')) {
			if (el === video || video.contains(el) || el.contains(video)) continue;
			const own = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent.trim()).join(' ').trim();
			const text = own || (el.matches('button, a[href]') ? el.getAttribute('aria-label') ?? el.tagName.toLowerCase() : '');
			const r = el.getBoundingClientRect();
			if (!text || !r.width || !r.height || r.right <= box.left || r.left >= box.right || r.bottom <= box.top || r.top >= box.bottom) continue;
			const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
			if (hit === video) {
				out.push({ text: text.slice(0, 40), covered: true });
				continue;
			}
			let ratio = null;
			for (let n = el; n && !n.contains(video); n = n.parentElement) {
				const [cr, cg, cb, a = 1] = rgba(getComputedStyle(n).backgroundColor);
				if (a === 1 && cr !== undefined && +getComputedStyle(n).opacity === 1) {
					const [hi, lo] = [light(rgba(getComputedStyle(el).color)), light([cr, cg, cb])].sort((x, y) => y - x);
					ratio = (hi + 0.05) / (lo + 0.05);
					break;
				}
			}
			out.push({ text: text.slice(0, 40), ratio });
		}
	}
	return out;
}

// The same page again with every font arriving late: how much the layout moves.
async function lateFonts(context, url) {
	const page = await context.newPage();
	await page.addInitScript(() => {
		window.__shift = 0;
		new PerformanceObserver((list) => {
			for (const e of list.getEntries()) if (!e.hadRecentInput) window.__shift += e.value;
		}).observe({ type: 'layout-shift', buffered: true });
	});
	await page.route('**/*', async (route) => {
		if (route.request().resourceType() === 'font') await new Promise((done) => setTimeout(done, 1500));
		await route.continue();
	});
	await page.goto(url, { waitUntil: 'networkidle' });
	await page.evaluate(() => document.fonts.ready);
	await page.waitForTimeout(500);
	const shift = await page.evaluate(() => window.__shift);
	await page.close();
	return shift;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
	const urls = process.argv.slice(2);
	const before = urls[0] === '--before' ? urls.splice(0, 2)[1] : undefined;
	if (!urls.length) {
		console.error('usage: measure.mjs [--before <url>] <url> [<url> ...]');
		process.exit(2);
	}
	const browser = await browserType().launch();
	let refused = 0;
	try {
		for (const url of urls) {
			const found = await measurePage(browser, url, { before });
			const stopped = found.some((r) => r.level === 'refuse');
			if (stopped) refused++;
			console.log(`${stopped ? 'REFUSED' : found.length ? 'passes with warnings' : 'passes'} ${url}`);
			for (const r of found)
				console.log(`  ${r.level === 'refuse' ? 'refused' : 'warning'}, ${r.measure}: found ${r.found}; limit ${r.limit}; nearest that passes: ${r.passes}; change: ${r.change}`);
		}
	} catch (e) {
		console.error(`not measured: ${e.message}`);
		process.exitCode = 2;
	} finally {
		await browser.close();
	}
	process.exitCode ||= refused ? 1 : 0;
}
