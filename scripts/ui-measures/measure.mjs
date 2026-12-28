#!/usr/bin/env node
// The font and video measures of one page, in a real browser. A page that
// fails any measure is refused; each refusal names the measure, the value
// found, the limit and what to change. Numbers: limits.mjs.
//
//   node scripts/ui-measures/measure.mjs <url> [<url> ...]
//
// Exit 0: every page passes. Exit 1: a page is refused. Exit 2: not measured.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { characters } from './font-file.mjs';
import { LIMITS as L } from './limits.mjs';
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

export async function measurePage(browser, url) {
	const refusals = [];
	const refuse = (measure, found, limit, change) =>
		refusals.push({ measure, found: String(found), limit: `${limit.text ?? limit.value} (${limit.from})`, change });
	const here = new URL(url).origin;
	const foreign = (u) => /^https?:/.test(u) && new URL(u).origin !== here;

	const context = await browser.newContext({ viewport: { width: L.narrowWidth.value, height: 740 }, reducedMotion: 'reduce' });
	try {
		const page = await context.newPage();
		await page.addInitScript(() => {
			window.__played = [];
			const play = HTMLMediaElement.prototype.play;
			HTMLMediaElement.prototype.play = function () {
				window.__played.push({ src: this.currentSrc || this.src, muted: this.muted });
				return play.call(this);
			};
		});
		const fonts = new Map(), scripts = [], media = new Set(), sizes = new Map(), pending = [];
		let measuring = false;
		page.on('request', (r) => {
			if (measuring) return;
			const type = r.resourceType();
			const isVideo = type === 'media' || /\.(mp4|webm|mov)(\?|$)/i.test(r.url());
			if (isVideo) media.add(r.url());
			if ((type === 'font' || isVideo) && foreign(r.url()))
				refuse(isVideo ? 'video source' : 'font source', new URL(r.url()).host, { text: 'the site itself only', from: L.otherHosts.from },
					'serve this file from the site');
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
						if (type === 'font') refuse('font weight', 'a font that did not arrive', { text: 'every font loads', from: L.otherHosts.from }, `fix ${r.url()}`);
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
				refuse('font weight', `${name} is ${kib(body.length)}`, { text: `${kib(L.fontFileBytes.value)} a file`, from: L.fontFileBytes.from }, 'subset the file to the letters the site writes');
			let has;
			try {
				has = characters(body);
			} catch (e) {
				refuse('font letters', `${name} cannot be read (${e.message})`, L.fontLetters, 'use a WOFF2 or TrueType file');
				continue;
			}
			const missing = [...L.fontLetters.value].filter((c) => !has.has(c.codePointAt(0)));
			if (missing.length)
				refuse('font letters', `${name} lacks ${missing.join(' ')}`, { text: 'Persian letters and digits, Portuguese accents', from: L.fontLetters.from },
					'use a face that has them, or add them to the subset');
		}
		if (total > L.fontPageBytes.value)
			refuse('font weight', `${kib(total)} on a first view`, { text: kib(L.fontPageBytes.value), from: L.fontPageBytes.from }, 'load fewer or smaller faces on this page');
		if (beside > L.facesBesideFallback.value)
			refuse('font weight', `${beside} faces beside Vazirmatn`, L.facesBesideFallback, 'use a type pair with fewer faces');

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
						if (w !== null) out.push({ family: r.family, off: w / base - 1 });
					}
					return out;
				},
				{ ref: FALLBACK.toString('base64'), text: PARAGRAPH, fetched: others }
			);
			for (const w of widths)
				if (Math.abs(w.off) > L.fontWidthOff.value)
					refuse('font fit', `${w.family} is ${(w.off * 100).toFixed(0)} % against Vazirmatn`, { text: `within ±${L.fontWidthOff.value * 100} %`, from: L.fontWidthOff.from },
						`set size-adjust near ${Math.round(100 / (1 + w.off))} % on its @font-face`);
		}

		// Both: a narrow screen.
		const wide = await page.evaluate(() => document.documentElement.scrollWidth);
		if (wide > L.narrowWidth.value)
			refuse('narrow screen', `${wide} px wide`, { text: `${L.narrowWidth.value} px`, from: L.narrowWidth.from }, 'let the widest element shrink or wrap');

		await videoMeasures(context, page, { refuse, media, sizes, scripts, url });

		if (fonts.size) {
			const shift = await lateFonts(context, url);
			if (shift > L.layoutShift.value)
				refuse('font jump on swap', shift.toFixed(3), L.layoutShift, 'give the fallback the same metrics (size-adjust, line-height) or preload the face');
		}
	} finally {
		await context.close();
	}
	return refusals;
}

async function videoMeasures(context, page, { refuse, media, sizes, scripts, url }) {
	const videos = await page.evaluate(() =>
		[...document.querySelectorAll('video')].map((v) => ({
			sources: [v.getAttribute('src'), ...[...v.querySelectorAll('source')].map((s) => s.getAttribute('src'))].filter(Boolean).map((s) => new URL(s, location.href).href),
			poster: v.getAttribute('poster') && new URL(v.getAttribute('poster'), location.href).href,
			autoplay: v.hasAttribute('autoplay'), muted: v.hasAttribute('muted'), loop: v.hasAttribute('loop'), controls: v.hasAttribute('controls')
		}))
	);
	if (!videos.length) return;
	const played = await page.evaluate(() => window.__played);
	const bytesOf = new Map();
	for (const at of new Set([...videos.flatMap((v) => v.sources), ...media])) {
		const res = await context.request.get(at).catch(() => null);
		if (res?.ok()) bytesOf.set(at, await res.body());
		else refuse('video file', `${at} did not arrive`, { text: 'every video loads', from: L.otherHosts.from }, 'fix the address');
	}
	for (const at of media)
		refuse('video weight before play', `${new URL(at).pathname} fetched with the page (${kib(bytesOf.get(at)?.length ?? 0)})`,
			{ text: 'no video bytes', from: L.videoBytesBeforePlay.from }, 'set preload="none" and do not start by itself');

	for (const v of videos) {
		for (const at of v.sources) {
			if (new URL(at).origin !== new URL(url).origin)
				refuse('video source', new URL(at).host, { text: 'the site itself only', from: L.otherHosts.from }, 'serve this file from the site');
			const body = bytesOf.get(at);
			if (!body) continue;
			const name = new URL(at).pathname, f = readVideo(body);
			if (!f.mp4 || !f.seconds || !f.codecs.length) {
				refuse('video file', `${name} is not a readable MP4`, L.videoCodecs, 'export as MP4 with H.264 and AAC');
				continue;
			}
			const other = f.codecs.filter((c) => !L.videoCodecs.value.includes(c));
			if (other.length) refuse('video file', `${name} uses ${other.join(', ')}`, { text: 'H.264 (avc1) and AAC (mp4a)', from: L.videoCodecs.from }, 'export again with those');
			const rate = (f.bytes * 8) / f.seconds;
			if (rate > L.videoBitsPerSecond.value)
				refuse('video file', `${name} is ${(rate / 1e6).toFixed(2)} Mbit/s`, { text: `${L.videoBitsPerSecond.value / 1e6} Mbit/s`, from: L.videoBitsPerSecond.from }, 'export at a lower bit rate');
			const loop = v.loop && v.muted;
			const max = loop ? L.videoLoopBytes : L.videoFileBytes;
			if (f.bytes > max.value)
				refuse('video file', `${name} is ${kib(f.bytes)}`, { text: `${kib(max.value)}${loop ? ' for a silent loop' : ''}`, from: max.from }, 'shorten the clip or lower its bit rate');
			if ((v.loop || f.seconds > L.stopNeededAfterSeconds.value) && !v.controls)
				refuse('video motion', `${name} has no way to stop it`, { text: `a stop control beyond ${L.stopNeededAfterSeconds.value} s`, from: L.stopNeededAfterSeconds.from }, 'add the controls attribute');
		}
		if (v.autoplay) {
			refuse('video motion', 'autoplay, which ignores "reduced motion"', { text: 'poster only', from: L.stopNeededAfterSeconds.from }, 'remove autoplay');
			if (!v.muted) refuse('video sound', 'sound can start by itself', { text: 'no sound without a press', from: L.stopNeededAfterSeconds.from }, 'remove autoplay, or add muted');
		}
		if (v.poster && (sizes.get(v.poster) ?? 0) > L.posterBytes.value)
			refuse('video weight before play', `poster is ${kib(sizes.get(v.poster))}`, { text: kib(L.posterBytes.value), from: L.posterBytes.from }, 'make the poster smaller');
	}
	for (const p of played) {
		refuse('video motion', 'a script started it under "reduced motion"', { text: 'poster only', from: L.stopNeededAfterSeconds.from }, 'start only on a press');
		if (!p.muted) refuse('video sound', 'sound started without a press', { text: 'no sound without a press', from: L.stopNeededAfterSeconds.from }, 'start only on a press');
	}

	for (const t of await page.evaluate(textOverVideo)) {
		if (t.ratio === null)
			refuse('video text', `"${t.text}" lies on the video with no opaque layer`, { text: `${L.textContrast.value}:1`, from: L.textContrast.from },
				'put an opaque background behind the text (video frames are not read here)');
		else if (t.ratio < L.textContrast.value)
			refuse('video text', `"${t.text}" is ${t.ratio.toFixed(2)}:1`, { text: `${L.textContrast.value}:1`, from: L.textContrast.from }, 'darken the layer or lighten the text');
	}

	const inline = await page.evaluate(() =>
		[...document.querySelectorAll('script:not([src])')].filter((s) => !s.type || /javascript|module/.test(s.type)).map((s) => s.textContent)
	);
	const all = Buffer.concat([...scripts, ...inline.map((s) => Buffer.from(s))]);
	const zipped = all.length ? gzipSync(all).length : 0;
	if (zipped > L.scriptGzipBytes.value)
		refuse('video script', `${zipped} B gzipped, all script on the page`, { text: `${L.scriptGzipBytes.value} B`, from: L.scriptGzipBytes.from }, "use the browser's own video controls");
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
			const text = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent.trim()).join(' ').trim();
			const r = el.getBoundingClientRect();
			if (!text || !r.width || !r.height || r.right <= box.left || r.left >= box.right || r.bottom <= box.top || r.top >= box.bottom) continue;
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
	if (!urls.length) {
		console.error('usage: measure.mjs <url> [<url> ...]');
		process.exit(2);
	}
	const browser = await browserType().launch();
	let refused = 0;
	try {
		for (const url of urls) {
			const found = await measurePage(browser, url);
			if (found.length) refused++;
			console.log(`${found.length ? 'REFUSED' : 'passes'} ${url}`);
			for (const r of found) console.log(`  ${r.measure}: found ${r.found}; limit ${r.limit}; change: ${r.change}`);
		}
	} catch (e) {
		console.error(`not measured: ${e.message}`);
		process.exitCode = 2;
	} finally {
		await browser.close();
	}
	process.exitCode ||= refused ? 1 : 0;
}
