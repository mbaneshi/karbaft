import { describe, expect, it } from 'vitest';
import { Problem } from '$lib/api';
import { AGENT } from './agent';
import codes from './field-codes.json';
import { fieldMessage, problemMessage } from './index';
import { UI } from './ui';
import { PROBLEMS as USAGE_PROBLEMS } from './usage';

const problem = (code?: string) =>
	new Problem({ status: 400, title: 'Bad', detail: 'English detail', code });

describe('problemMessage', () => {
	const expected: Record<string, string> = {
		'auth.unauthenticated': 'لطفاً دوباره وارد شوید.',
		'auth.invalid_credentials': 'نام کاربری یا رمز عبور درست نیست.',
		'auth.forbidden': 'اجازه‌ی این کار را ندارید.',
		'command.needs_approval': 'این کار به تأیید نیاز دارد.',
		'settings.conflict': 'این تنظیمات در جای دیگری تغییر کرده. صفحه را تازه کنید.',
		'validation.failed': 'چند مورد را باید اصلاح کنید.',
		rate_limited: 'تلاش‌ها زیاد بود؛ کمی بعد دوباره امتحان کنید.',
		'server.busy': 'سرور مشغول است؛ چند لحظهٔ دیگر دوباره امتحان کنید.',
		internal: 'خطای سرور. دوباره امتحان کنید.'
	};
	for (const [code, text] of Object.entries(expected)) {
		it(`maps ${code}`, () => expect(problemMessage(problem(code))).toBe(text));
	}
	for (const code of ['entity.not_found', 'entity.conflict', 'module.disabled', 'command.not_found', 'settings.unknown_group', 'request.malformed']) {
		it(`covers ${code} with Persian text`, () => {
			const m = problemMessage(problem(code));
			expect(m).not.toBe(problemMessage(problem('nope')));
			expect(m).not.toMatch(/[a-z]/i);
		});
	}
	it('falls back for unknown or missing codes', () => {
		expect(problemMessage(problem('who.knows'))).toBe(problemMessage(problem()));
		expect(problemMessage(problem())).not.toMatch(/[a-z]/i);
	});
});

describe('fieldMessage', () => {
	it('distinguishes empty from too short', () => {
		expect(fieldMessage('minLength', 1)).toBe('این خانه نباید خالی باشد.');
		expect(fieldMessage('minLength', 5)).toBe('کوتاه‌تر از حد مجاز است.');
		expect(fieldMessage('minLength')).toBe('کوتاه‌تر از حد مجاز است.');
	});
	const expected: Record<string, string> = {
		maxLength: 'بلندتر از حد مجاز است.',
		pattern: 'قالب درست نیست.',
		type: 'نوع مقدار درست نیست.',
		required: 'این خانه لازم است.',
		additionalProperties: 'فیلد ناشناخته.',
		enum: 'یکی از گزینه‌ها را انتخاب کنید.'
	};
	for (const [kw, text] of Object.entries(expected)) {
		it(`maps ${kw}`, () => expect(fieldMessage(kw)).toBe(text));
	}
	// Codes introduced in S1 (pages, blocks, leads): each has its own copy.
	const s1: Record<string, string> = {
		slug: 'نشانی فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد و نباید از نشانی‌های رزروشده باشد.',
		'slug.taken': 'این نشانی پیش‌تر استفاده شده است.',
		phone: 'شمارهٔ موبایل درست نیست.',
		minItems: 'تعداد موارد کمتر از حد مجاز است.',
		maxItems: 'تعداد موارد بیشتر از حد مجاز است.',
		'block.id': 'شناسه‌ی بلوک فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد.',
		'block.unknown': 'این نوع بلوک شناخته نیست.',
		'block.duplicate_id': 'شناسه‌ی این بلوک تکراری است.'
	};
	for (const [kw, text] of Object.entries(s1)) {
		it(`maps S1 code ${kw}`, () => {
			expect(fieldMessage(kw)).toBe(text);
			expect(fieldMessage(kw)).not.toBe(fieldMessage('invalid'));
		});
	}
	it('falls back for unknown keywords, with no ASCII letters anywhere', () => {
		const fb = fieldMessage('invalid');
		expect(fieldMessage('whatever')).toBe(fb);
		for (const kw of ['minLength', 'maxLength', 'pattern', 'type', 'required', 'additionalProperties', 'enum', 'minimum', 'maximum', 'invalid', ...Object.keys(s1)]) {
			expect(fieldMessage(kw, 1)).not.toMatch(/[a-z]/i);
			expect(fieldMessage(kw, 3)).not.toMatch(/[a-z]/i);
		}
	});
});

describe('a record with two values for one field', () => {
	it('says on any screen what to do, not that something is wrong with the input', () => {
		const p = new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '': 'record.two_values' } });
		expect(problemMessage(p)).toBe(fieldMessage('record.two_values'));
		expect(problemMessage(p)).toContain('فرمِ خودِ پرونده');
	});
});

describe('the one table of visitor field messages', () => {
	it('the visitor codes come from the shared table', () => {
		expect(fieldMessage('phone')).toBe(codes.phone.fa);
		expect(fieldMessage('required')).toBe(codes.required.fa);
		expect(fieldMessage('maxLength')).toBe(codes.maxLength.fa);
		expect(fieldMessage('consent')).toBe(codes.consent.fa);
		expect(fieldMessage('minLength', 1)).toBe(codes.minLength.fa);
		expect(fieldMessage('whatever')).toBe(codes[''].fa);
	});
	it('the persian messages did not change', () => {
		expect(fieldMessage('required')).toBe('این خانه لازم است.');
		expect(fieldMessage('maxLength')).toBe('بلندتر از حد مجاز است.');
		expect(fieldMessage('phone')).toBe('شمارهٔ موبایل درست نیست.');
		expect(fieldMessage('minLength', 1)).toBe('این خانه نباید خالی باشد.');
		expect(fieldMessage('whatever')).toBe('مقدار درست نیست.');
	});
});

describe('UI copy', () => {
	for (const [k, v] of Object.entries(UI)) {
		it(`${k} is non-empty Persian`, () => {
			expect(v).not.toBe('');
			expect(v).not.toMatch(/[a-z]/i);
		});
	}
	it('has distinct strings', () => expect(new Set(Object.values(UI)).size).toBe(Object.keys(UI).length));
});

describe('a paused assistant', () => {
	const paused = (extra: { unfinished?: boolean; charged_rial?: number } = {}) =>
		problemMessage(new Problem({ status: 503, title: '', detail: '', code: 'agent.paused', ...extra }));

	it('has its own line when the message was never started', () => {
		expect(paused()).not.toBe(problemMessage(problem('nope')));
		expect(paused()).not.toContain('کامل نشد');
	});
	it('says a half-way answer is unfinished and what it cost', () => {
		expect(paused({ unfinished: true, charged_rial: 12000 })).toContain('کامل نشد');
		expect(paused({ unfinished: true, charged_rial: 12000 })).toContain('۱۲٬۰۰۰ ریال');
		expect(paused({ unfinished: true, charged_rial: 0 })).toContain('چیزی');
		expect(paused({ unfinished: true, charged_rial: 0 })).not.toContain('ریال');
		expect(paused({ unfinished: true })).toContain('کامل نشد');
		expect(paused({ unfinished: true })).not.toContain('ریال');
	});
});

describe('S2 copy', () => {
	it('messages has Persian for all S2 codes', () => {
		const codes = ['changeset.not_found', 'changeset.decided', 'changeset.stale', 'agent.unavailable', 'agent.conversation_not_found', 'block.not_found', 'block.taken', 'block.type'];
		const fb = problemMessage(problem('nope'));
		for (const c of codes) {
			const m = problemMessage(problem(c));
			expect(m).not.toBe(fb);
			expect(m).not.toMatch(/[a-z]/i);
		}
		expect(problemMessage(problem('changeset.stale'))).toBe('صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.');
		expect(problemMessage(problem('agent.unavailable'))).toBe('دستیار هوش مصنوعی فعلاً در دسترس نیست.');
	});
	it('says in Persian why a site with AI off or without a local model gets no answer', () => {
		const fb = problemMessage(problem('nope'));
		for (const c of ['ai.off', 'ai.no_local_model']) {
			const m = problemMessage(problem(c));
			expect(m).not.toBe(fb);
			expect(m).not.toMatch(/[a-z]/i);
		}
		expect(problemMessage(problem('ai.off'))).toBe('هوش مصنوعی در تنظیمات این سایت خاموش است.');
	});
	it('AGENT strings are distinct Persian', () => {
		const vals = Object.values(AGENT);
		expect(new Set(vals).size).toBe(vals.length);
		for (const v of vals) expect(v).not.toMatch(/[a-z]/i);
	});
});

describe('feature problem codes (registry)', () => {
	it('merges a feature file\'s PROBLEMS without editing the index', () => {
		expect(problemMessage(problem('wallet.insufficient_funds'))).toBe(USAGE_PROBLEMS['wallet.insufficient_funds']);
		expect(problemMessage(problem('payment.unavailable'))).toBe(USAGE_PROBLEMS['payment.unavailable']);
	});
});
