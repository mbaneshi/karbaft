import { describe, expect, it } from 'vitest';
import app from '../app.html?raw';
import error from '../error.html?raw';
import { LOST as EN } from './messages/en/lost';
import { LOST as FA_EXPORT } from './messages/lost';
import { LOST as PT } from './messages/pt/lost';

/** The two pages that stand alone carry the words themselves: the same ones as the messages. */
describe('the words shown when the program did not arrive', () => {
	for (const [file, html] of Object.entries({ 'app.html': app, 'error.html': error })) {
		it(`${file} says them in the three languages, with the button`, () => {
			const doc = new DOMParser().parseFromString(html, 'text/html');
			const root: ParentNode = doc.querySelector('template')?.content ?? doc;
			for (const [lang, words] of Object.entries({ fa: FA_EXPORT, en: EN, pt: PT })) {
				const box = root.querySelector(`.karb-lost [data-l="${lang}"]`)!;
				expect(box.querySelector('p')?.textContent, lang).toBe(words.piece);
				expect(box.querySelector('button')?.textContent, lang).toBe(words.load);
				expect(box.querySelector('button')?.getAttribute('onclick'), lang).toBe('location.reload()');
			}
		});
	}
});
