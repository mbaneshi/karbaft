import { describe, expect, it } from 'vitest';
import { codeDigits, phoneToSend } from './phone';

describe('phoneToSend', () => {
	it('cleans what was typed and leaves the country to the server', () => {
		for (const [raw, sent] of [
			['09121234567', '09121234567'],
			['۰۹۱۲۱۲۳۴۵۶۷', '09121234567'],
			['+98 912 123 4567', '+989121234567'],
			['912-123-4567', '9121234567'],
			['912 345 678', '912345678'],
			['+351 912 345 678', '+351912345678'],
			['00351 (912) 345678', '00351912345678']
		]) {
			expect(phoneToSend(raw)).toBe(sent);
		}
	});
	it('refuses what cannot be a phone number', () => {
		for (const raw of ['0912', '', 'abc', '+', '912+345678', '1'.repeat(18)]) {
			expect(phoneToSend(raw)).toBeNull();
		}
	});
	it('makes codes Latin', () => {
		expect(codeDigits(' ۱۲۳ ٤٥6 ')).toBe('123456');
	});
});
