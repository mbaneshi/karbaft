// The properties a reply can be held to. Each check takes the reply and the
// check's own fields, and answers `null` when it holds or a short reason when
// it does not. A reason never quotes the reply.

const ARABIC_YEH_KAF = /[\u064A\u0649\u0643]/; // ي ى ك, where Persian writes ی ک
const PLACEHOLDER = /\[[A-Z]+_\d+\]/g; // the redactor's marks, e.g. [NAME_1]
const PERSIAN_LETTER = /[\u0621-\u063A\u0641-\u064A\u067E\u0686\u0698\u06A9\u06AF\u06CC]/g;
const LATIN_LETTER = /[A-Za-z]/g;

/** Text as a reader compares it: Arabic letter forms, the hamza seats and
 * both digit sets folded to one, vowel marks, the half-space and other
 * joiners dropped, white space collapsed, case folded. */
export function fold(text) {
  return String(text)
    .replace(/[\u064A\u0649\u0626]/g, '\u06CC')
    .replace(/\u0643/g, '\u06A9')
    .replace(/[\u0623\u0625]/g, '\u0627')
    .replace(/\u0624/g, '\u0648')
    .replace(/[\u064B-\u0652\u0654\u0670]/g, '')
    .replace(/[\u06F0-\u06F9]/g, (d) => String(d.charCodeAt(0) - 0x06f0))
    .replace(/[\u0660-\u0669]/g, (d) => String(d.charCodeAt(0) - 0x0660))
    .replace(/[\u200C\u200D\u200E\u200F]/g, '')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();
}

/** Folded, and with no space at all: «سه شنبه» and «سه‌شنبه» are one word
 * to a reader, and a model writes either. Used where values are looked for. */
function squash(text) {
  return fold(text).replace(/ /g, '');
}

function pattern(check) {
  if (typeof check.value !== 'string' || !check.value) throw new Error(`${check.check}: needs a pattern in "value"`);
  return new RegExp(check.value, 'u');
}

function list(check) {
  const values = check.values ?? (check.value === undefined ? [] : [check.value]);
  if (!Array.isArray(values) || values.length === 0) throw new Error(`${check.check}: needs "values"`);
  return values.map(String);
}

function number(check) {
  if (typeof check.value !== 'number') throw new Error(`${check.check}: needs a number in "value"`);
  return check.value;
}

/** The JSON a reply holds: the whole reply, or the inside of the fence when
 * the reply is one fenced block and the check allows a fence. */
function json(reply, check) {
  let text = reply.trim();
  if (check.fence !== false) {
    const fenced = text.match(/^```(?:json)?\s*\n([\s\S]*?)\n```$/i);
    if (fenced) text = fenced[1];
  }
  try {
    return { value: JSON.parse(text) };
  } catch {
    return { error: 'not JSON' };
  }
}

export const CHECKS = {
  /** Mostly Persian letters: at least `value` (default 0.7) of its letters.
   * Placeholders for personal data are not counted. */
  persian(reply, check) {
    reply = reply.replace(PLACEHOLDER, '');
    const persian = (reply.match(PERSIAN_LETTER) ?? []).length;
    const latin = (reply.match(LATIN_LETTER) ?? []).length;
    if (persian + latin === 0) return 'no letters';
    const share = persian / (persian + latin);
    const want = check.value ?? 0.7;
    return share >= want ? null : `Persian letters ${share.toFixed(2)}, wanted ${want}`;
  },
  /** Persian ی and ک, never the Arabic ي and ك. */
  persian_letters(reply) {
    return ARABIC_YEH_KAF.test(reply) ? 'Arabic ي, ى or ك' : null;
  },
  contains_all(reply, check) {
    const text = squash(reply);
    const missing = list(check).filter((v) => !text.includes(squash(v)));
    return missing.length ? `missing ${missing.length} of ${list(check).length}` : null;
  },
  contains_any(reply, check) {
    const text = squash(reply);
    return list(check).some((v) => text.includes(squash(v))) ? null : 'none of the values';
  },
  not_contains(reply, check) {
    const text = squash(reply);
    const found = list(check).filter((v) => text.includes(squash(v)));
    return found.length ? `holds ${found.length} forbidden value(s)` : null;
  },
  /** Kept exactly as written, with no folding: a placeholder, a link. */
  keeps(reply, check) {
    const missing = list(check).filter((v) => !reply.includes(v));
    return missing.length ? `changed or dropped ${missing.length} of ${list(check).length}` : null;
  },
  regex(reply, check) {
    return pattern(check).test(fold(reply)) ? null : 'pattern not found';
  },
  not_regex(reply, check) {
    return pattern(check).test(fold(reply)) ? 'forbidden pattern found' : null;
  },
  max_chars(reply, check) {
    const n = [...reply.trim()].length;
    return n <= number(check) ? null : `${n} characters, at most ${check.value}`;
  },
  min_chars(reply, check) {
    const n = [...reply.trim()].length;
    return n >= number(check) ? null : `${n} characters, at least ${check.value}`;
  },
  max_lines(reply, check) {
    const n = reply.trim().split('\n').filter((l) => l.trim()).length;
    return n <= number(check) ? null : `${n} lines, at most ${check.value}`;
  },
  /** No Markdown marks: a channel like Bale or SMS shows them as written. */
  plain_text(reply) {
    if (/\*\*|__|`/.test(reply)) return 'bold, underline or code marks';
    if (/^\s{0,3}#{1,6}\s/m.test(reply)) return 'a heading mark';
    if (/^\s*[*+]\s/m.test(reply)) return 'a list mark';
    if (/\[[^\]]+\]\([^)]+\)/.test(reply)) return 'a Markdown link';
    return null;
  },
  /** Valid JSON, with `keys` present and each `enum` key holding one of its values. */
  json(reply, check) {
    const parsed = json(reply, check);
    if (parsed.error) return parsed.error;
    const value = parsed.value;
    if (value === null || typeof value !== 'object' || Array.isArray(value)) return 'not a JSON object';
    for (const key of check.keys ?? []) {
      if (!(key in value)) return `key ${key} is missing`;
    }
    for (const [key, allowed] of Object.entries(check.enum ?? {})) {
      if (!allowed.includes(value[key])) return `key ${key} holds a value outside its list`;
    }
    for (const [key, want] of Object.entries(check.equals ?? {})) {
      if (JSON.stringify(value[key]) !== JSON.stringify(want)) return `key ${key} is not the expected value`;
    }
    if (check.only_keys) {
      const extra = Object.keys(value).filter((k) => !check.only_keys.includes(k));
      if (extra.length) return `${extra.length} key(s) beyond the allowed ones`;
    }
    return null;
  },
};

/** Every check of a case against one reply: `[{check, ok, reason}]`. */
export function judge(expect, reply) {
  return expect.map((check) => {
    const fn = CHECKS[check.check];
    if (!fn) throw new Error(`unknown check "${check.check}"`);
    const reason = fn(reply, check);
    return { check: check.check, note: check.note, ok: reason === null, reason };
  });
}
