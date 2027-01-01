/**
 * The line a reader sees when their words did not load: the page stands in the
 * words it has, and this offers to load it again. Its own words are here, in
 * the program, since the file that holds the others is the one that is missing.
 * Imports nothing that imports a message file (`$lib/words` waits on this).
 */
import { DIR, LOCALE } from './i18n';

const SAY = {
	en: { line: 'The words of this page did not load.', again: 'Load again' },
	pt: { line: 'As palavras desta página não carregaram.', again: 'Carregar de novo' }
};

export function showLostWords(): void {
	const say = SAY[LOCALE === 'pt' ? 'pt' : 'en'];
	const box = document.createElement('div');
	// Another window about a lost piece looks for this, so a reader is not told twice.
	box.id = 'karb-lost-words';
	box.setAttribute('role', 'alert');
	box.dir = DIR;
	box.lang = LOCALE;
	box.style.cssText =
		'position:fixed;inset-inline:0;bottom:0;z-index:1000;display:flex;flex-wrap:wrap;gap:0.75rem;align-items:center;justify-content:center;padding:0.75rem 1rem;background:var(--color-surface-raised);border-top:2px solid var(--color-state-danger);color:var(--color-text-default);font:inherit';
	const again = document.createElement('button');
	again.type = 'button';
	again.style.cssText =
		'min-height:2.5rem;padding:0.25rem 1rem;border:1px solid var(--color-border-default);border-radius:var(--radius-control,0.5rem);background:var(--color-surface-page);color:inherit;font:inherit;cursor:pointer';
	again.textContent = say.again;
	again.onclick = () => location.reload();
	box.append(say.line, again);
	document.body.append(box);
}
