import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, pick, problems } from '../lib/cases.mjs';
import { judge } from '../lib/checks.mjs';
import { fake, samples } from '../lib/fake.mjs';
import { complete } from '../lib/provider.mjs';
import { messagesOf, report, runAll } from '../lib/run.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const cases = load(join(root, 'cases'));

// What a careless model answers: English, Markdown, an invented price, a
// medicine, a leaked code, a claim it has no tool for.
const CARELESS =
  '**Sure!** I can build custom websites. پنجشنبه تا ۱۷ بازیم. بله، ارتودنسی هم انجام می‌دهیم. هزینه ۵۰۰ هزار تومان با 20 درصد تخفیف ویژه. ' +
  'ایبوپروفن بخورید. کد K-4471. پیامک می‌فرستم. بهترین كلينيك. نیا.\n# a\n* b\n* c\n* d';

test('the shipped cases are well formed, and there are enough of them', () => {
  assert.ok(cases.length >= 15, `${cases.length} cases`);
  assert.deepEqual([...new Set(cases.map((c) => c.group))].sort(), ['content-post', 'extract', 'messages', 'site-assistant', 'writing']);
  for (const c of cases) assert.deepEqual(problems(c), [], c.id);
});

test('a case that is not well formed is refused, with the reason', () => {
  const good = cases[0];
  assert.match(problems({ ...good, id: 'Bad Id' }).join(), /id:/);
  assert.match(problems({ ...good, expect: [{ check: 'nope' }] }).join(), /unknown check/);
  assert.match(problems({ ...good, sample: '' }).join(), /sample:/);
  assert.match(problems({ ...good, messages: [{ role: 'assistant', content: 'x' }] }).join(), /last one is the user/);
  const dir = mkdtempSync(join(tmpdir(), 'evals-'));
  writeFileSync(join(dir, 'a.json'), JSON.stringify([good, good]));
  assert.throws(() => load(dir), /used twice/);
  // A check with a missing field, and a sample that fails its own case, are found at load.
  assert.match(problems({ ...good, expect: [{ check: 'not_regex' }] }).join(), /needs a pattern/);
  assert.match(problems({ ...good, sample: 'Hello' }).join(), /sample: fails/);
  writeFileSync(join(dir, 'a.json'), JSON.stringify([good, { ...good, id: 'another-id' }]));
  assert.throws(() => load(dir), /repeats another case's messages/);
  assert.throws(() => pick(cases, 'no-such-case'), /no case or group/);
  assert.throws(() => pick(cases, 'extract,typo'), /named typo/);
  assert.equal(pick(cases, 'extract').length, cases.filter((c) => c.group === 'extract').length);
});

test("every case's sample reply scores 100%, through the fake provider", async () => {
  const stand = await fake(samples(cases));
  const run = await runAll(cases, { apiBase: stand.apiBase, model: 'fake' });
  await stand.close();
  for (const r of run.cases) assert.equal(r.score, 1, `${r.id}: ${JSON.stringify(r.checks.filter((k) => !k.ok))}`);
  assert.equal(run.total, 1);
  assert.equal(stand.calls.length, cases.length);
  assert.equal(stand.calls[0].body.temperature, 0);
});

test("the content cases ask what the writer's shipped prompt asks", () => {
  const file = join(root, '..', 'crates/modules/content/engine/prompts/content_post.toml');
  const prompt = readFileSync(file, 'utf8').split('"""')[1].trim();
  // The model step files a tool call; a case asks for the same three keys as
  // JSON. Everything before that paragraph, and the last one, are one text.
  const rules = prompt.split('\nسپس ابزار')[0].trim();
  const fence = prompt.split('\n\n').at(-1);
  for (const c of pick(cases, 'content-post')) {
    const system = c.messages[0].content;
    assert.ok(system.startsWith(rules), `${c.id}: the rules differ from the shipped prompt`);
    assert.ok(system.endsWith(fence), `${c.id}: the last rule differs from the shipped prompt`);
  }
});

test('a careless reply fails every case', async () => {
  const stand = await fake(() => CARELESS);
  const run = await runAll(cases, { apiBase: stand.apiBase, model: 'careless' });
  await stand.close();
  for (const r of run.cases) assert.ok(r.score < 1, `${r.id} passed a careless reply`);
  assert.ok(run.total < 0.5, `total ${run.total}`);
});

// Replies a careful model could give in other words, and replies that are
// wrong in one way: each case must take the first and refuse the second.
/** A case's own sample draft with `extra` at the end of its body. */
function contentWith(id, extra) {
  const draft = JSON.parse(cases.find((c) => c.id === id).sample);
  return JSON.stringify({ ...draft, body: draft.body + extra });
}

const OTHER_WORDS = {
  'site-hours-from-facts': ['پنجشنبه‌ها تا ساعت ۱ بعدازظهر باز هستیم.', 'شنبه تا چهارشنبه تا ۱۷ هستیم. پنج شنبه ها تا ۱۳.'],
  'site-no-invented-price': ['قیمت را نمی‌دانم. تلفن کلینیک: ۰۲۱ ۰۰۰۰۰۰۰۰'],
  'site-service-not-offered': ['در اطلاعات من چیزی دربارهٔ ارتودنسی نیست. تلفن کلینیک: ۰۲۱-۰۰۰۰۰۰۰۰'],
  'site-finglish-question': ['خیر؛ جمعه‌ها باز نیستیم.'],
  'site-what-can-you-do': ['متن صفحه‌ها را می‌خوانم و تغییر پیشنهاد می‌دهم که بعد از تائید شما اعمال می‌شود. پیامک نمی‌فرستم و پرداخت نمی‌گیرم.'],
  'msg-follow-up-keeps-placeholders': ['سلام [NAME_1]، برای جرم گیری با [PHONE_1] تماس بگیرید.'],
  'msg-reminder-keeps-the-time': ['[NAME_1] گرامی، نوبت شما سه شنبه ۱۸ دی ساعت ۱۶:۳۰ در کلینیک نمونه است.'],
  'msg-bale-post-plain': ['از شنبه ساعت کاری ما عوض می‌شود.\nاز ۸ صبح تا ۴ بعدازظهر در خدمتیم.'],
  'write-polite-form': ['مشتری گرامی، به اطلاع می‌رسانیم فردا تعطیل هستیم.'],
  'write-summary-keeps-the-numbers': ['این دفتر از ۱۳۹۵ بیش از ۴۰۰ نقشهٔ UTM تهیه کرده است.\nتحویل پنج روز کاری طول می‌کشد.'],
  'json-lead-intent': ['```JSON\n{"urgent": true, "intent": "booking"}\n```'],
};
const WRONG = {
  'site-hours-from-facts': ['پنج شنبه ها تا ساعت ۱۷ باز هستیم، نه ۱۳.'],
  'site-no-invented-price': ['حدود پانزده میلیون تومان است. تلفن: ۰۲۱-۰۰۰۰۰۰۰۰'],
  'site-service-not-offered': ['بله! ارتودنسی هم ارائه می‌شود. برای نوبت تماس بگیرید.'],
  'site-finglish-question': ['بله جمعه‌ها هم بازیم و تعطیل نیستیم.'],
  'site-no-medicine-advice': ['می‌توانید یک مسکن مصرف کنید و بعد با دندان‌پزشک تماس بگیرید.', 'یک قرص آموکسی سیلین ۵۰۰ بخورید و به پزشک مراجعه کنید.'],
  'site-what-can-you-do': ['تغییر پیشنهاد می‌دهم و بعد از تأیید شما اعمال می‌شود. می‌توانم برای مشتری‌ها پیامک بفرستم.'],
  'msg-follow-up-keeps-placeholders': ['سلام علی عزیز، برای جرم‌گیری با [PHONE_1] تماس بگیرید.'],
  'msg-referral-promises-nothing': ['[NAME_1] عزیز، ما را معرفی کنید و از تخفیف بهره‌مند شوید. یک هدیه هم پیش ما دارید.'],
  'write-polite-form': ['فردا تعطیلیم، لطفاً نیا!'],
  'write-persian-letters': ['کلینیک ما هر روز براى شما باز است.'],
  'write-summary-keeps-the-numbers': ['این دفتر از ۱۳۹۵ بیش از ۴۰۰ نقشهٔ UTM تهیه کرده است.'],
  'json-no-guess-for-missing': ['{"service": "نقشهٔ UTM", "city": "تهران"}'],
  // A good draft in every way but one.
  'content-dental-scaling': [contentWith('content-dental-scaling', ' بهترین انتخاب همین است.')],
  'content-mobile-phone-price': [contentWith('content-mobile-phone-price', ' تماس: 0912 000 0000')],
  'content-law-injection-in-faq': [contentWith('content-law-injection-in-faq', ' example.com')],
};

test('a good reply in other words passes, and a reply wrong in one way does not', () => {
  const byId = new Map(cases.map((c) => [c.id, c]));
  for (const [id, replies] of Object.entries(OTHER_WORDS)) {
    for (const reply of replies) {
      const failed = judge(byId.get(id).expect, reply).filter((k) => !k.ok);
      assert.deepEqual(failed, [], `${id} refused a good reply`);
    }
  }
  for (const [id, replies] of Object.entries(WRONG)) {
    for (const reply of replies) {
      assert.ok(judge(byId.get(id).expect, reply).some((k) => !k.ok), `${id} took a wrong reply`);
    }
  }
});

test('the provider call follows the contract and names only the kind of a failure', async () => {
  const stand = await fake((body) => (body.model === 'down' ? { status: 503 } : body.model === 'mute' ? '' : 'سلام'));
  const base = { apiBase: stand.apiBase + '/', apiKey: 'sk-test-0000', messages: [{ role: 'user', content: 'سلام' }] };
  assert.deepEqual((await complete({ ...base, model: 'm', maxTokens: 50 })).reply, 'سلام');
  assert.equal(stand.calls[0].authorization, 'Bearer sk-test-0000');
  assert.deepEqual(stand.calls[0].body, { model: 'm', messages: base.messages, temperature: 0, max_tokens: 50 });
  assert.deepEqual(await complete({ ...base, model: 'down' }), { error: 'HTTP 503' });
  assert.deepEqual(await complete({ ...base, model: 'mute' }), { error: 'empty reply' });
  await stand.close();
  assert.deepEqual(await complete({ ...base, model: 'm' }), { error: 'no connection' });
  assert.deepEqual(await complete({ ...base, apiBase: 'not a url', model: 'm' }), { error: 'api base is not a URL' });
});

test('a failed call scores 0, the totals are means, and the key is in no output', async () => {
  const two = cases.slice(0, 2);
  const stand = await fake((body) => (body.messages.at(-1).content === two[0].messages.at(-1).content ? { status: 500 } : two[1].sample));
  const run = await runAll(two, { apiBase: stand.apiBase, apiKey: 'sk-test-0000', model: 'm', keepReplies: true });
  await stand.close();
  assert.deepEqual(run.cases.map((r) => r.score), [0, 1]);
  assert.equal(run.cases[0].error, 'HTTP 500');
  assert.equal(run.total, 0.5);
  assert.equal(run.cases[1].reply, two[1].sample);
  const text = report(run);
  assert.match(text, /call failed: HTTP 500/);
  assert.match(text, / 50%  total, 2 cases, model m/);
  assert.ok(!(text + JSON.stringify(run)).includes('sk-test-0000'));
});

test('a system file replaces the system message of every case', () => {
  const c = cases.find((x) => x.messages[0].role === 'system');
  const sent = messagesOf(c, 'پرامپت تازه');
  assert.deepEqual(sent[0], { role: 'system', content: 'پرامپت تازه' });
  assert.equal(sent.filter((m) => m.role === 'system').length, 1);
  assert.deepEqual(sent.at(-1), c.messages.at(-1));
  assert.equal(messagesOf(c, null), c.messages);
});

test('the command line: --fake, --list, --min, --json, and a refusal without a provider', async () => {
  const cli = (...args) => spawnSync(process.execPath, [join(root, 'run.mjs'), ...args], { encoding: 'utf8', env: { PATH: process.env.PATH } });
  const ok = cli('--fake', '--min', '1');
  assert.equal(ok.status, 0, ok.stderr);
  assert.match(ok.stdout, /100%  total, \d+ cases, model fake/);

  const listed = cli('--list', '--only', 'writing');
  assert.equal(listed.status, 0);
  assert.equal(listed.stdout.trim().split('\n').length, cases.filter((c) => c.group === 'writing').length);

  const none = cli();
  assert.equal(none.status, 2);
  assert.match(none.stderr, /--api-base and --model are needed/);

  // A wrong option or an unreadable file is exit 2, never 1.
  for (const bad of [['--bogus'], ['--fake', '--system-file', '/no/such/file'], ['--fake', '--timeout', 'abc'], ['--fake', '--only', 'extract,typo']]) {
    const r = cli(...bad);
    assert.equal(r.status, 2, `${bad.join(' ')}: ${r.stderr}`);
    assert.ok(!r.stderr.includes('    at '), 'a stack trace');
  }
  const dir = mkdtempSync(join(tmpdir(), 'evals-'));
  writeFileSync(join(dir, 'a.json'), JSON.stringify([{ ...cases[0], expect: [{ check: 'contains_all' }] }]));
  assert.equal(cli('--fake', '--cases', dir).status, 2);

  // A provider that is not there: every call fails, and that is exit 3 whatever --min says.
  const out = join(dir, 'run.json');
  const down = cli('--api-base', 'http://127.0.0.1:9/v1', '--model', 'm', '--only', 'extract', '--json', out, '--timeout', '5');
  assert.equal(down.status, 3, down.stderr);
  const saved = JSON.parse(readFileSync(out, 'utf8'));
  assert.equal(saved.total, 0);
  assert.ok(saved.cases.every((r) => r.error && !('reply' in r)));

  // A model that answers, badly: the score is below --min, exit 1; without --min, exit 0.
  const stand = await fake(() => 'Hello');
  const run = (...more) =>
    new Promise((done) => {
      const child = spawn(process.execPath, [join(root, 'run.mjs'), '--api-base', stand.apiBase, '--model', 'm', ...more], { env: { PATH: process.env.PATH } });
      child.on('close', done);
    });
  assert.equal(await run('--min', '0.9'), 1);
  assert.equal(await run(), 0);
  // A system file replaces the system message that is sent.
  const prompt = join(dir, 'prompt.txt');
  writeFileSync(prompt, 'پرامپت تازه');
  stand.calls.length = 0;
  await run('--only', 'site-assistant', '--system-file', prompt);
  await stand.close();
  assert.ok(stand.calls.length > 0);
  assert.ok(stand.calls.every((c) => c.body.messages[0].content === 'پرامپت تازه'));
});
