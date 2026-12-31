import { beforeAll, describe, expect, it, vi } from 'vitest';

// The files are loaded on a Portuguese dashboard, so helpers that format by language answer in Portuguese.
const loaders = import.meta.glob('./pt/*.ts') as Record<string, () => Promise<Record<string, unknown>>>;
let files: Record<string, Record<string, unknown>> = {};

function strings(v: unknown, at = ''): [string, string][] {
	if (typeof v === 'string') return [[at, v]];
	if (v && typeof v === 'object' && !Array.isArray(v)) {
		return Object.entries(v).flatMap(([k, x]) => strings(x, at ? `${at}.${k}` : k));
	}
	if (typeof v === 'function') {
		// A text built from numbers and names: look at what it says for a few inputs.
		const f = v as (...a: unknown[]) => unknown;
		const out: [string, string][] = [];
		for (const args of [[0, 1], [1, 1], [2, 1], ['a', 'b', 'c'], [true]]) {
			try {
				const r = f(...args);
				if (typeof r === 'string') out.push([at, r]);
			} catch {
				/* a call with the wrong kind of input */
			}
		}
		return out;
	}
	return [];
}

// European Portuguese, not Brazilian: words a Portuguese reader would find foreign.
const BRAZILIAN = /\b(senha|você|vocês|celular|arquivo|tela|usuário|usuários|salvar|baixar|clicar|deletar|e-mail de contato)\b/i;
const PERSIAN = /[\u0600-\u06FF]/;

describe('Portuguese message files', () => {
	let all: { file: string; name: string; path: string; text: string }[] = [];

	beforeAll(async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		files = Object.fromEntries(await Promise.all(Object.entries(loaders).map(async ([f, load]) => [f, await load()])));
		all = Object.entries(files).flatMap(([file, mod]) =>
			Object.entries(mod).flatMap(([name, tree]) => strings(tree).map(([path, text]) => ({ file, name, path, text })))
		);
		localStorage.removeItem('karb.dashboard.lang');
	});

	it('has texts', () => {
		expect(all.length).toBeGreaterThan(100);
	});

	it('has no Persian letters', () => {
		expect(all.filter((t) => PERSIAN.test(t.text)).map((t) => `${t.file} ${t.path}`)).toEqual([]);
	});

	it('uses European Portuguese words', () => {
		expect(all.filter((t) => BRAZILIAN.test(t.text)).map((t) => `${t.file} ${t.path}: ${t.text}`)).toEqual([]);
	});

	it('keeps the provider word lower case inside a sentence', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		const { APPT } = await import('../../routes/appointments/messages');
		const w = APPT.words('Colaborador');
		expect(w.intro).toContain('separadas por colaborador.');
		expect(w.none).toContain('«Colaborador»');
		localStorage.removeItem('karb.dashboard.lang');
	});

	it('shows on a Portuguese dashboard', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		const { SHELL } = await import('./shell');
		const { LOGIN } = await import('./login');
		const { ACCOUNT } = await import('./account');
		const { phrase } = await import('$lib/phrase');
		const { LANGUAGES } = await import('./languages');
		expect(SHELL.signOut).toBe('Terminar sessão');
		expect(SHELL.sections.booking).toBe('Marcações');
		expect(LOGIN.title).toBe('Iniciar sessão');
		expect(LOGIN.wrongCode(1)).toContain('1 vez');
		expect(phrase(ACCOUNT.revoked, { n: 2 })).toBe('Sessão terminada em 2 outros dispositivos.');
		expect(LANGUAGES.names.pt).toBe('Português');
		localStorage.removeItem('karb.dashboard.lang');
	});
});
