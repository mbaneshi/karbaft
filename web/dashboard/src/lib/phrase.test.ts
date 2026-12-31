import { afterEach, describe, expect, it, vi } from 'vitest';
import { REGISTRY } from './i18n';
import kept from './messages/sentences.json';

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

	it('writes an amount with thousands, and a year, a phone or a code as it was given: as text', async () => {
		const { phrase } = await on('en');
		expect(phrase('{rial} rial, year {year}, phone {phone}', { rial: 1405, year: '1405', phone: '09121234567' })).toBe('1,405 rial, year 1405, phone 09121234567');
	});

	it('chooses the form by {n} alone, whatever other numbers stand beside it', async () => {
		const { phrase } = await on('en');
		const text = { one: '{n} order in {days} days', other: '{n} orders in {days} days' } as const;
		expect(phrase(text, { days: 1, n: 2 })).toBe('2 orders in 1 days');
		expect(phrase(text, { days: 7, n: 1 })).toBe('1 order in 7 days');
	});

	it('gives plain text: markup in a value stays letters', async () => {
		const { phrase } = await on('en');
		expect(phrase('Hello {name}', { name: '<b>x</b>' })).toBe('Hello <b>x</b>');
	});

	it('shows a place that got no value, and is not fooled by a name every object has', async () => {
		const { phrase } = await on('en');
		expect(phrase('{who} {constructor}' as string, { n: 1 })).toBe('{who} {constructor}');
	});

	it('falls back to `other` for a form the language does not write', async () => {
		const { phrase } = await on('pt');
		// Portuguese has the form `many` for a million.
		expect(phrase({ one: 'um', other: 'outros {n}' }, { n: 1_000_000 })).toMatch(/^outros 1/);
		expect(phrase({ other: '{n}' }, { n: 0 })).toBe('0');
	});
});

it('a place forgotten, misspelt or too many is a type error on the page (held by svelte-check)', async () => {
	const { ACCOUNT } = await import('./messages/account');
	const { COLLEAGUES } = await import('./messages/colleagues');
	const { phrase } = await import('./phrase');
	const wrong = () => {
		// @ts-expect-error forgotten
		phrase(COLLEAGUES.offTitle, {});
		// @ts-expect-error misspelt
		phrase(COLLEAGUES.offTitle, { nam: 'a' });
		// @ts-expect-error one too many
		phrase(COLLEAGUES.offTitle, { name: 'a', day: 'b' });
		// @ts-expect-error a count must be a number
		phrase(ACCOUNT.revoked, { n: '2' });
		// @ts-expect-error forgotten count
		phrase(ACCOUNT.revoked, {});
	};
	expect(wrong).toBeTypeOf('function');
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
const FORMS = ['none', 'zero', 'one', 'two', 'few', 'many', 'other'];
const isCounted = (v: object): v is Record<string, string> => 'other' in v && Object.entries(v).every(([k, s]) => FORMS.includes(k) && typeof s === 'string') && Object.values(v).some((s) => placesOf(String(s)) !== '');

/** Every text of a file with the places it has. A sentence that counts is one text; a function is none yet. */
function texts(v: unknown, at = ''): [string, string][] {
	if (typeof v === 'string') return [[at, placesOf(v)]];
	if (typeof v === 'function') return [[at, 'a function']];
	if (v === null || typeof v !== 'object') return [];
	if (isCounted(v)) {
		const { other, ...forms } = v;
		// A form may leave a place out ("no other device"), never name one that `other` has not.
		const known = placesOf(other).split(' ');
		const strange = Object.entries(forms).flatMap(([form, s]) => placesOf(s).split(' ').filter((p) => p && !known.includes(p)).map((p) => `${form}: {${p}}`));
		return [[at, [placesOf(other), known.includes('n') ? '' : 'counts without {n}', ...strange].filter(Boolean).join(' ')]];
	}
	return Object.entries(v).flatMap(([k, x]) => texts(x, at ? `${at}.${k}` : k));
}

/** Texts that show the braces to the reader: what an owner types in a notice. They are never filled. */
const SHOWS_BRACES = new Set(['crm.noticeTextHint', 'crm.noticeNameToken']);

/** `lib/messages/colleagues.ts` is `colleagues`, `routes/shop/messages.ts` is `shop`. */
const addressOf = (file: string) => file.replace(/^lib\/messages\/|^routes\/|\/messages\.ts$|\.ts$/g, '');

describe('the files of sentences', async () => {
	await Promise.all(Object.values({ ...import.meta.glob(['./messages/*.ts', '!./messages/*.test.ts']), ...import.meta.glob('../routes/**/messages.ts') }).map((load) => load()));
	const files = REGISTRY.filter((f) => /^(lib\/messages\/|routes\/.*messages\.ts$)/.test(f.file) && !/\.test\.ts$/.test(f.file));
	const all = files.flatMap(({ file, fa }) => texts(fa).map(([at, places]) => [`${addressOf(file)}${at && '.'}${at}`, places] as const));

	it('were found', () => expect(new Set(files.map((f) => f.file)).size).toBeGreaterThan(40));

	it('have the same places in each sentence in every language', () => {
		for (const { file, fa, en, pt } of files) {
			const source = new Map(texts(fa));
			for (const [lang, twin] of [['en', en], ['pt', pt]] as const)
				for (const [at, places] of texts(twin)) if (source.has(at) && !SHOWS_BRACES.has(`${addressOf(file)}.${at}`)) expect(`${file} ${lang} ${at}: ${places}`).toBe(`${file} ${lang} ${at}: ${source.get(at)}`);
		}
	});

	it('keep every address, and lose functions only', () => {
		const sentences = all.filter(([, p]) => p !== '' && p !== 'a function').filter(([a]) => !SHOWS_BRACES.has(a)).map(([a]) => a).sort();
		const functions = all.filter(([, p]) => p === 'a function').map(([a]) => a).sort();
		expect(sentences.filter((a, i) => sentences[i - 1] === a), 'two sentences with one address').toEqual([]);
		expect(kept.sentences.filter((a) => !sentences.includes(a)), 'an address in use is gone').toEqual([]);
		// A new sentence joins the list, a function that became one leaves its own: copy the printed list over sentences.json.
		const now = { sentences, functions };
		if (JSON.stringify(now) !== JSON.stringify(kept)) console.info(JSON.stringify(now));
		expect(now).toEqual(kept);
	});
});
