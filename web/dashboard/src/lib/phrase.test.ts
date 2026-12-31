import { afterEach, describe, expect, it, vi } from 'vitest';
import { REGISTRY } from './i18n';

/** The message files whose sentences are texts already. A file is added when its last function is gone. */
const DONE = import.meta.glob(['./messages/account.ts', './messages/colleagues.ts', './messages/brief.ts']);

async function on(lang: 'fa' | 'en' | 'pt') {
	localStorage.setItem('karb.dashboard.lang', lang);
	vi.resetModules();
	const [{ phrase }, { ACCOUNT }, { BRIEF }, { COLLEAGUES }] = await Promise.all([
		import('./phrase'),
		import('./messages/account'),
		import('./messages/brief'),
		import('./messages/colleagues')
	]);
	return { phrase, ACCOUNT, BRIEF, COLLEAGUES };
}
afterEach(() => localStorage.removeItem('karb.dashboard.lang'));

describe('a sentence with its places filled', () => {
	it('puts a text in as it is and a number in the digits of the language', async () => {
		const { phrase } = await on('fa');
		expect(phrase('{name}، {n} روز', { name: 'a1', n: 1200 })).toBe('a1، ۱٬۲۰۰ روز');
		expect((await on('en')).phrase('{name}, {n} days', { name: 'a1', n: 1200 })).toBe('a1, 1,200 days');
	});

	it('takes the place from what the text says, in any order and as often as it says', async () => {
		const { phrase } = await on('en');
		expect(phrase('{b} {a} {b}', { a: 'x', b: 'y' })).toBe('y x y');
	});

	it('never reads a value as a text of its own', async () => {
		const { phrase } = await on('en');
		expect(phrase('{name} {n}', { name: '{n} $& $1', n: 3 })).toBe('{n} $& $1 3');
	});

	it('shows a place that got no value, and is not fooled by a name every object has', async () => {
		const { phrase } = await on('en');
		expect(phrase('{who} {constructor}', { n: 1 })).toBe('{who} {constructor}');
	});

	it('falls back to `other` for a form the language does not write', async () => {
		const { phrase } = await on('pt');
		// Portuguese has the form `many` for a million.
		expect(phrase({ one: 'um', other: 'outros {n}' }, { n: 1_000_000 })).toMatch(/^outros 1/);
		expect(phrase({ other: '{n}' }, { n: 0 })).toBe('0');
	});
});

/** The words these functions gave before they became texts, in each language. */
describe('the sample files say what they said', () => {
	it.each([
		['fa', ['دستگاه دیگری وارد نبود.', 'از ۱ دستگاه دیگر خارج شدید.', 'از ۲ دستگاه دیگر خارج شدید.'], ['مهلت باقی‌مانده: 04:59', 'لغو اتصال ساخته‌شده در D', 'شمارهٔ ثبت‌شده: H'], ['۲ روز است بی‌پاسخ مانده', 'و ۲ مورد دیگر در صندوق تأیید'], ['N خاموش شود؟', 'این مال N است.']],
		['en', ['No other device was signed in.', 'Signed out of 1 other device.', 'Signed out of 2 other devices.'], ['Time left: 04:59', 'Unlink the link created on D', 'Registered number: H'], ['Unanswered for 2 day(s)', 'And 2 more in the approvals inbox'], ['Switch off N?', 'This one is N’s.']],
		['pt', ['Nenhum outro dispositivo tinha a sessão iniciada.', 'Sessão terminada em 1 outro dispositivo.', 'Sessão terminada em 2 outros dispositivos.'], ['Tempo restante: 04:59', 'Desligar a ligação criada em D', 'Número registado: H'], ['Sem resposta há 2 dia(s)', 'E mais 2 na caixa de aprovações'], ['Desativar N?', 'Este é de N.']]
	] as const)('%s', async (lang, revoked, account, brief, colleagues) => {
		const { phrase, ACCOUNT: A, BRIEF: B, COLLEAGUES: C } = await on(lang);
		expect([0, 1, 2].map((n) => phrase(A.revoked, { n }))).toEqual(revoked);
		expect([phrase(A.chatExpiresIn, { time: '04:59' }), phrase(A.chatUnlinkFor, { date: 'D' }), phrase(A.phoneCurrent, { number: 'H' })]).toEqual(account);
		expect([phrase(B.why.lead, { days: 2 }), phrase(B.others, { n: 2 })]).toEqual(brief);
		expect([phrase(C.offTitle, { name: 'N' }), phrase(C.theirs, { name: 'N' })]).toEqual(colleagues);
	});
});

const placesOf = (s: string) => [...new Set([...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]))].sort().join(' ');
const isCounted = (v: object) => 'other' in v && Object.keys(v).every((k) => ['none', 'zero', 'one', 'two', 'few', 'many', 'other'].includes(k)) && placesOf(String((v as { other: unknown }).other)) !== '';

/** Every text of a file with the places it has; a sentence that counts is one text, by its `other`. */
function texts(v: unknown, at = ''): [string, string][] {
	if (typeof v === 'string') return [[at, placesOf(v)]];
	if (typeof v === 'function') return [[at, 'IS A FUNCTION']];
	if (v === null || typeof v !== 'object') return [];
	if (isCounted(v)) {
		const { other, ...forms } = v as Record<string, string>;
		// A form may leave a place out ("no other device"), never name one that `other` has not.
		const known = placesOf(other).split(' ');
		const strange = Object.entries(forms).flatMap(([form, s]) => placesOf(s).split(' ').filter((p) => p && !known.includes(p)).map((p) => `${form}: {${p}}`));
		return [[at, [placesOf(other), ...strange].join(' ')]];
	}
	return Object.entries(v).flatMap(([k, x]) => texts(x, at ? `${at}.${k}` : k));
}

describe('a file of sentences', () => {
	it('holds no function, and each language has the same places in each sentence', async () => {
		// Earlier cases loaded these files again, each with a registry of its own.
		vi.resetModules();
		const { REGISTRY: files } = (await import('./i18n')) as { REGISTRY: typeof REGISTRY };
		for (const load of Object.values(DONE)) await load();
		await Promise.all([import('./messages/account'), import('./messages/brief'), import('./messages/colleagues')]);
		const done = files.filter((f) => Object.keys(DONE).some((d) => f.file.endsWith(d.slice(2))));
		expect(done).toHaveLength(Object.keys(DONE).length);
		for (const { file, fa, en, pt } of done) {
			const source = texts(fa);
			expect(source.filter(([, p]) => p !== '').length, file).toBeGreaterThan(0);
			expect(texts(en), `${file} en`).toEqual(source);
			expect(texts(pt), `${file} pt`).toEqual(source);
		}
	});
});
