import { describe, expect, it } from 'vitest';
import en from './messages/en/server-names.json';
import pt from './messages/pt/server-names.json';
import { inEnglish } from './serverNames';

const english = en as Record<string, string>;
const portuguese = pt as Record<string, string>;

const HOLES = /\{=?\}/g;
const PERSIAN = /[\u0600-\u06FF]/;
const BRAZILIAN = /\b(senha|você|vocês|celular|arquivo|arquivos|tela|telas|usuário|usuários|salvar|baixar|deletar)\b/i;

/** How many names still have no Portuguese twin. It can only go down: lower it when more are added. */
const ALLOWED_MISSING = 0;

describe('Portuguese server names', () => {
	it('has no name English lacks (a typo would never show)', () => {
		expect(Object.keys(portuguese).filter((k) => !(k in english))).toEqual([]);
	});

	it('keeps the program-filled holes in the same order', () => {
		const wrong = Object.entries(portuguese).filter(([k, v]) => (english[k]!.match(HOLES) ?? []).join() !== (v.match(HOLES) ?? []).join());
		expect(wrong.map(([k]) => k)).toEqual([]);
	});

	it('keeps the program-filled holes of the Persian name in English', () => {
		const wrong = Object.entries(english).filter(([fa, v]) => (fa.match(HOLES) ?? []).join() !== (v.match(HOLES) ?? []).join());
		expect(wrong.map(([k]) => k)).toEqual([]);
	});

	it('has no Persian letters; Brazilian wording is printed', () => {
		const texts = Object.entries(portuguese);
		expect(texts.filter(([, v]) => PERSIAN.test(v)).map(([k]) => k)).toEqual([]);
		for (const [, v] of texts.filter(([, v]) => BRAZILIAN.test(v))) console.info(`Brazilian wording: ${v}`);
	});

	it('has no empty text', () => {
		expect(Object.values(portuguese).filter((v) => !v.trim())).toEqual([]);
	});

	it('counts what is missing', () => {
		const missing = Object.keys(english).filter((k) => !(k in portuguese)).length;
		console.info(`Portuguese server names: ${Object.keys(english).length - missing} of ${Object.keys(english).length}.`);
		expect(missing).toBeLessThanOrEqual(ALLOWED_MISSING);
	});

	it('shows in a definition read, with English where a name is missing', () => {
		const [fa, text] = Object.entries(portuguese)[0]!;
		const dictionary = { ...english, ...portuguese };
		expect(inEnglish({ label: fa }, dictionary).label).toBe(text);
		expect(inEnglish({ label: fa }, english).label).toBe(english[fa]);
		const only = { ...english, ...Object.fromEntries(Object.entries(portuguese).slice(1)) };
		expect(inEnglish({ label: fa }, only).label).toBe(english[fa]); // no Portuguese twin: English
	});
});
