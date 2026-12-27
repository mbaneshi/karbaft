import { LOCALE } from '$lib/i18n';
import { loadTwins, twinChain } from 'virtual:karb-twins';

/**
 * Words the failure screen needs, in the languages that are always in the bundle: this
 * file loads before any message file and cannot depend on one.
 */
const FAILED: Record<string, { text: string; button: string }> = {
	fa: { text: 'بارگذاری زبان انجام نشد. اتصال اینترنت را بررسی کنید و صفحه را دوباره باز کنید.', button: 'بارگذاری دوباره' },
	en: { text: 'The language files did not load. Check your connection and reload the page.', button: 'Reload' },
	pt: { text: 'Não foi possível carregar o idioma. Verifique a ligação e recarregue a página.', button: 'Recarregar' }
};

/** A plain page instead of an empty screen: a sentence and a button, built without innerHTML. */
function showFailure(): void {
	const t = FAILED[LOCALE] ?? FAILED.en;
	const box = document.createElement('div');
	box.setAttribute('role', 'alert');
	box.style.cssText = 'font:16px/1.7 system-ui,sans-serif;max-width:32rem;margin:20vh auto;padding:1rem;text-align:center';
	const p = document.createElement('p');
	p.textContent = t.text;
	const b = document.createElement('button');
	b.textContent = t.button;
	b.style.cssText = 'font:inherit;padding:.5rem 1.25rem;cursor:pointer';
	b.addEventListener('click', () => location.reload());
	box.append(p, b);
	document.body.replaceChildren(box);
}

/** The owner's language words load before the first screen (top-level await): one retry, then the plain page. */
async function loadWords(): Promise<boolean> {
	for (let attempt = 0; attempt < 2; attempt++) {
		try {
			await loadTwins(twinChain());
			return true;
		} catch (e) {
			// Try once more, then say so; the reason goes to the console for whoever looks.
			console.error('language files did not load', e);
		}
	}
	return false;
}

if (!(await loadWords())) {
	showFailure();
	// The app must not start on missing words.
	await new Promise<void>(() => {});
}
