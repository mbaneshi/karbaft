// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
/**
 * The page's head asks for the words of the reader's language together with the
 * program; the program itself could ask only after it had arrived, one more
 * trip on a slow line. The names are the build's (`.svelte-kit/chunks.json`),
 * so the lines are written where the page is made from `app.html`.
 */
import { existsSync, readFileSync } from 'node:fs';

/** The words files of each language; Portuguese needs the English one too. */
export function wordsFiles(list) {
	const of = (lang) => Object.keys(list).filter((f) => list[f].some((m) => m.endsWith(`virtual:words-${lang}`)));
	const en = of('en');
	return { en, pt: [...en, ...of('pt')] };
}

/** The same choice as `readLocale` in `$lib/i18n`: the stored one, else the server's mark, else Persian. */
export function wordsScript(files, base) {
	const paths = Object.fromEntries(Object.entries(files).map(([lang, list]) => [lang, list.map((f) => `${base}/${f}`)]));
	return `<script>{let l=null;try{l=localStorage.getItem('karb.dashboard.lang')}catch{}if(l!=='fa'&&l!=='en'&&l!=='pt')l=document.documentElement.dataset.defaultLang;for(const h of(${JSON.stringify(paths)})[l]??[]){const e=document.createElement('link');e.rel='modulepreload';e.href=h;document.head.appendChild(e)}}</script>`;
}

export function wordsHead(base, list = '.svelte-kit/chunks.json') {
	return existsSync(list) ? wordsScript(wordsFiles(JSON.parse(readFileSync(list, 'utf8'))), base) : '';
}
