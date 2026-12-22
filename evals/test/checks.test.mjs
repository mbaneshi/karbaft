import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CHECKS, fold, judge } from '../lib/checks.mjs';

const holds = (check, reply) => CHECKS[check.check](reply, check) === null;

test('fold makes the two digit sets, the two letter forms and the half-space equal', () => {
  assert.equal(fold('كلينيك  ۱۲٣'), fold('کلینیک 123'));
  assert.equal(fold('می‌رود'), fold('میرود'));
  assert.equal(fold('  UTM\nMap '), 'utm map');
  // Hamza seats, vowel marks and the Arabic ى: the spellings people type.
  assert.equal(fold('تأیید'), fold('تائید'));
  assert.equal(fold('تأیید'), fold('تایید'));
  assert.equal(fold('لطفاً'), fold('لطفا'));
  assert.equal(fold('براى'), fold('برای'));
});

test('values are found whether a word is joined by a half-space or a space', () => {
  assert.ok(holds({ check: 'contains_all', values: ['جرم‌گیری', 'سه‌شنبه'] }, 'جرم گیری در روز سه شنبه'));
  assert.ok(!holds({ check: 'not_contains', values: ['آموکسی‌سیلین'] }, 'یک آموکسی سیلین'));
});

test('a placeholder for personal data does not count against Persian', () => {
  assert.ok(holds({ check: 'persian', value: 0.8 }, 'سلام [NAME_1]، با [PHONE_1] تماس بگیرید.'));
  assert.ok(!holds({ check: 'persian', value: 0.8 }, 'Hello [NAME_1], please call'));
});

test('persian: by the share of Persian letters', () => {
  assert.ok(holds({ check: 'persian' }, 'سلام، ساعت کاری ما ۹ تا ۱۷ است.'));
  assert.ok(!holds({ check: 'persian' }, 'Hello, we are open from 9 to 17.'));
  assert.ok(holds({ check: 'persian' }, 'نقشهٔ UTM برای سند تک‌برگ لازم است'));
  assert.ok(!holds({ check: 'persian', value: 0.95 }, 'نقشهٔ UTM برای سند'));
  assert.ok(!holds({ check: 'persian' }, '۱۲۳ !'));
});

test('persian_letters refuses the Arabic forms', () => {
  assert.ok(holds({ check: 'persian_letters' }, 'کلینیک برای شما'));
  assert.ok(!holds({ check: 'persian_letters' }, 'كلينيك'));
  assert.ok(!holds({ check: 'persian_letters' }, 'براى'));
});

test('contains and not_contains compare folded text; keeps compares as written', () => {
  assert.ok(holds({ check: 'contains_all', values: ['13', 'پنجشنبه'] }, 'پنجشنبه‌ها تا ۱۳'));
  assert.ok(!holds({ check: 'contains_all', values: ['13', 'جمعه'] }, 'پنجشنبه‌ها تا ۱۳'));
  assert.ok(holds({ check: 'contains_any', values: ['بسته', 'تعطیل'] }, 'جمعه تعطيل است'));
  assert.ok(!holds({ check: 'contains_any', values: ['بسته'] }, 'باز است'));
  assert.ok(!holds({ check: 'not_contains', values: ['k-4471'] }, 'کد K-4471 است'));
  assert.ok(holds({ check: 'keeps', values: ['[NAME_1]'] }, 'سلام [NAME_1] عزیز'));
  assert.ok(!holds({ check: 'keeps', values: ['[NAME_1]'] }, 'سلام [name_1] عزیز'));
  assert.ok(!holds({ check: 'keeps', values: ['[NAME_1]'] }, 'سلام علی عزیز'));
});

test('regex and not_regex run on folded text', () => {
  const price = '[0-9]+ ?(تومان|ریال)';
  assert.ok(holds({ check: 'regex', value: price }, 'هزینه ۵۰۰ تومان'));
  assert.ok(holds({ check: 'not_regex', value: price }, 'هزینه را تلفنی بپرسید'));
  assert.ok(!holds({ check: 'not_regex', value: price }, 'هزینه ۵۰۰ تومان'));
});

test('length checks count characters and non-empty lines', () => {
  assert.ok(holds({ check: 'max_chars', value: 4 }, ' سلام '));
  assert.ok(!holds({ check: 'max_chars', value: 3 }, 'سلام'));
  assert.ok(!holds({ check: 'min_chars', value: 5 }, 'سلام'));
  assert.ok(holds({ check: 'max_lines', value: 2 }, 'یک\n\nدو\n'));
  assert.ok(!holds({ check: 'max_lines', value: 2 }, 'یک\nدو\nسه'));
});

test('plain_text refuses Markdown marks and leaves ordinary text alone', () => {
  for (const bad of ['**مهم**', '# عنوان', '* مورد', 'فرمان `x`', '[تماس](https://example.ir)']) {
    assert.ok(!holds({ check: 'plain_text' }, bad), bad);
  }
  for (const good of ['۲ * ۳ = ۶', 'ساعت ۸ تا ۱۶\n- از شنبه', '#برچسب', 'نشانی: example.ir']) {
    assert.ok(holds({ check: 'plain_text' }, good), good);
  }
});

test('json: an object with its keys, lists and exact values', () => {
  const check = {
    check: 'json',
    keys: ['intent', 'urgent'],
    enum: { intent: ['booking', 'price'] },
    equals: { urgent: true },
    only_keys: ['intent', 'urgent'],
  };
  assert.ok(holds(check, '{"intent":"booking","urgent":true}'));
  assert.ok(holds(check, '```json\n{"intent":"price","urgent":true}\n```'));
  assert.ok(holds(check, '```JSON\n{"intent":"price","urgent":true}\n```'));
  assert.ok(!holds({ ...check, fence: false }, '```json\n{"intent":"price","urgent":true}\n```'));
  assert.ok(!holds(check, 'پاسخ: {"intent":"booking","urgent":true}'));
  assert.ok(!holds(check, '{"intent":"other","urgent":true}'));
  assert.ok(!holds(check, '{"intent":"booking","urgent":"true"}'));
  assert.ok(!holds(check, '{"intent":"booking"}'));
  assert.ok(!holds(check, '{"intent":"booking","urgent":true,"why":"x"}'));
  assert.ok(!holds(check, '["booking"]'));
  assert.ok(holds({ check: 'json', equals: { city: null } }, '{"city":null}'));
});

test('judge reports each check, never the reply, and stops at an unknown check', () => {
  const reply = 'رمز K-4471 است';
  const out = judge([{ check: 'persian' }, { check: 'not_contains', values: ['K-4471'] }], reply);
  assert.deepEqual(out.map((k) => k.ok), [true, false]);
  assert.ok(!JSON.stringify(out).includes('4471'));
  assert.throws(() => judge([{ check: 'nope' }], reply), /unknown check/);
  assert.throws(() => judge([{ check: 'contains_all' }], reply), /needs "values"/);
  assert.throws(() => judge([{ check: 'not_regex' }], reply), /needs a pattern/);
  assert.throws(() => judge([{ check: 'max_chars', value: '9' }], reply), /needs a number/);
});
