import { describe, expect, it } from 'vitest';
import { codeDigits, normalizeMobile } from './phone';

describe('normalizeMobile', () => {
	it('accepts the usual ways to write a mobile', () => {
		for (const raw of ['09121234567', '۰۹۱۲۱۲۳۴۵۶۷', '+98 912 123 4567', '00989121234567', '912-123-4567']) {
			expect(normalizeMobile(raw)).toBe('09121234567');
		}
	});
	it('refuses anything else', () => {
		for (const raw of ['02112345678', '0912', '', 'abc', '091212345678']) {
			expect(normalizeMobile(raw)).toBeNull();
		}
	});
	it('makes codes Latin', () => {
		expect(codeDigits(' ۱۲۳ ٤٥6 ')).toBe('123456');
	});
});
