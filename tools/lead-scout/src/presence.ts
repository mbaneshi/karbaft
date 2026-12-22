import { isSocialUrl } from "./normalize.ts";
import type { Presence } from "./schema.ts";
import { USER_AGENT } from "./overpass.ts";
import { lookup as dnsLookup } from "node:dns/promises";

const UA_TOKEN = "lead-scout";
const MAX_BYTES = 512 * 1024;

/**
 * robots.txt check for path "/". Uses the group for our token if present,
 * else `*`. Longest-match with Allow beating Disallow on ties.
 */
export function robotsAllowsRoot(robots: string, token = UA_TOKEN): boolean {
  type Group = { agents: string[]; rules: { allow: boolean; path: string }[] };
  const groups: Group[] = [];
  let cur: Group | null = null;
  let lastWasAgent = false;
  for (const rawLine of robots.split(/\r?\n/)) {
    const line = rawLine.replace(/#.*/, "").trim();
    const m = /^([A-Za-z-]+)\s*:\s*(.*)$/.exec(line);
    if (!m) continue;
    const key = m[1]!.toLowerCase();
    const val = m[2]!.trim();
    if (key === "user-agent") {
      if (!cur || !lastWasAgent) {
        cur = { agents: [], rules: [] };
        groups.push(cur);
      }
      cur.agents.push(val.toLowerCase());
      lastWasAgent = true;
    } else if ((key === "allow" || key === "disallow") && cur) {
      cur.rules.push({ allow: key === "allow", path: val });
      lastWasAgent = false;
    } else lastWasAgent = false;
  }
  const mine = groups.filter((g) => g.agents.some((a) => a !== "*" && token.toLowerCase().includes(a)));
  const chosen = mine.length ? mine : groups.filter((g) => g.agents.includes("*"));
  let best: { allow: boolean; len: number } | null = null;
  for (const g of chosen) {
    for (const r of g.rules) {
      if (r.path === "") continue; // empty Disallow = allow everything
      const pattern = r.path.replace(/\$$/, "");
      const prefix = pattern.split("*")[0] ?? "";
      if (!"/".startsWith(prefix) && !(pattern === "/*" || pattern === "*")) continue;
      const len = r.path.length;
      if (!best || len > best.len || (len === best.len && r.allow)) best = { allow: r.allow, len };
    }
  }
  return best ? best.allow : true;
}

const BOOKING_RE = /(نوبت ?دهی|نوبت ?گیری|رزرو|نوبت آنلاین|نوبت اینترنتی|دریافت نوبت|اخذ نوبت|booking|appointment|book now|paziresh24|nobat\.ir|doctoreto|drsaina)/i;

/** A way to reach the business from the page: a call or mail link, a chat link, a form, or a "contact us" link. */
const CONTACT_RE = /(href\s*=\s*["']?(tel:|mailto:|https?:\/\/(wa\.me|api\.whatsapp\.com)\/)|<form[\s>]|تماس با ما|ارتباط با ما|contact[- ]us)/i;

/** One spelling for matching: Persian yeh and kaf, a space for a half-space. */
function plainPersian(s: string): string {
  return s.replace(/[يى]/g, "ی").replace(/ك/g, "ک").replace(/&zwnj;|[\u200c\s]+/g, " ");
}

/** Under this many characters of visible text there is no page to judge. */
const MIN_PAGE_TEXT = 200;

/** A page that is not the site itself: it sends the reader on, or holds next to nothing. */
export function notTheSite(html: string): string | null {
  if (/<meta[^>]+http-equiv\s*=\s*["']?refresh/i.test(html)) return "page refreshes itself";
  const visible = html
    .replace(/<(script|style|noscript|template)\b[\s\S]*?<\/\1\s*>/gi, " ")
    .replace(/<[^>]*>/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  return visible.length < MIN_PAGE_TEXT ? "page is nearly empty" : null;
}

const bareHost = (url: string) => new URL(url).hostname.toLowerCase().replace(/^www\./, "");

/** Pure analysis of a fetched homepage. Never extracts names, phones or emails. */
export function analyseHtml(
  html: string,
  finalUrl: string,
): Pick<Presence, "https" | "mobile_viewport" | "booking_hint" | "contact_hint" | "social_links"> {
  const https = finalUrl.startsWith("https://");
  const mobile_viewport = /<meta[^>]+name\s*=\s*["']?viewport["']?[^>]*>/i.test(html);
  const text = plainPersian(html);
  const booking_hint = BOOKING_RE.test(text);
  const contact_hint = CONTACT_RE.test(text);
  const social = new Set<string>();
  for (const m of html.matchAll(/href\s*=\s*["']([^"']+)["']/gi)) {
    const href = m[1]!;
    if (!/^https?:\/\//i.test(href)) continue;
    if (isSocialUrl(href)) {
      try {
        const u = new URL(href);
        social.add(`${u.hostname.replace(/^www\./, "")}${u.pathname.replace(/\/$/, "")}`);
      } catch {
        /* ignore */
      }
    }
  }
  return { https, mobile_viewport, booking_hint, contact_hint, social_links: [...social].sort() };
}

export type Lookup = (host: string) => Promise<string[]>;

const systemLookup: Lookup = async (host) => (await dnsLookup(host, { all: true })).map((a) => a.address);

/** Whether an address is on the public internet (not this machine, a private network or a reserved block). */
export function isPublicAddress(ip: string): boolean {
  const v4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(ip.replace(/^::ffff:/i, ""));
  if (v4) {
    const [a, b] = [Number(v4[1]), Number(v4[2])];
    if (a === 0 || a === 10 || a === 127 || a >= 224) return false;
    if (a === 100 && b >= 64 && b <= 127) return false;
    if (a === 169 && b === 254) return false;
    if (a === 172 && b >= 16 && b <= 31) return false;
    if (a === 192 && (b === 168 || b === 0)) return false;
    if (a === 198 && (b === 18 || b === 19)) return false;
    return true;
  }
  const v6 = ip.toLowerCase();
  if (!v6.includes(":")) return false;
  if (v6 === "::" || v6 === "::1") return false;
  // Unique local, link local, multicast, and v4 addresses written inside v6.
  return !/^(f[cd]|fe[89ab]|ff|64:ff9b:|::ffff:|2002:)/.test(v6);
}

/**
 * A page this tool may read: plain http(s) on the standard port, no login in
 * the address, and a host that resolves only to public addresses. Anything
 * else is refused before a request is made.
 */
export async function assertPublicUrl(url: string, lookup: Lookup): Promise<URL> {
  const u = new URL(url);
  if (u.protocol !== "https:" && u.protocol !== "http:") throw new Error("not a web address");
  if (u.username || u.password || u.port) throw new Error("address not allowed");
  const host = u.hostname.replace(/^\[|\]$/g, "");
  const addresses = await lookup(host);
  if (addresses.length === 0 || !addresses.every(isPublicAddress)) throw new Error("address not public");
  return u;
}

const MAX_HOPS = 3;

/** A status that means "not for you", not "broken". */
const REFUSING = new Set([401, 403, 429, 503]);

const CERTIFICATE = /CERT|certificate|self.?signed|ALTNAME|UNABLE_TO_VERIFY/i;
const codeOf = (e: unknown) => String((e as { code?: unknown })?.code ?? "");

/** GET that follows at most three redirects, checking each hop like the first address. */
async function publicGet(
  url: string,
  doFetch: typeof fetch,
  lookup: Lookup,
  init: RequestInit,
  timeoutMs: number,
): Promise<{ res: Response; url: string }> {
  let at = url;
  for (let hop = 0; hop <= MAX_HOPS; hop++) {
    await assertPublicUrl(at, lookup);
    const res = await doFetch(at, { ...init, redirect: "manual", signal: AbortSignal.timeout(timeoutMs) });
    const to = res.status >= 300 && res.status < 400 ? res.headers.get("location") : null;
    if (!to) return { res, url: at };
    await res.body?.cancel().catch(() => {});
    at = new URL(to, at).toString();
  }
  throw new Error("too many redirects");
}

export function score(p: Pick<Presence, "has_website" | "https" | "mobile_viewport" | "booking_hint" | "social_links">): number {
  return [p.has_website, p.https, p.mobile_viewport, p.booking_hint, p.social_links.length > 0].filter(Boolean).length;
}

async function readCapped(res: Response): Promise<string> {
  const reader = res.body?.getReader();
  if (!reader) return "";
  const chunks: Uint8Array[] = [];
  let total = 0;
  while (total < MAX_BYTES) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    total += value.byteLength;
  }
  await reader.cancel().catch(() => {});
  return new TextDecoder().decode(Buffer.concat(chunks).subarray(0, MAX_BYTES));
}

/** Homepage-only presence check for one website. One robots.txt + one GET. */
export async function checkPresence(
  sourceRef: string,
  website: string,
  opts: { fetchImpl?: typeof fetch; timeoutMs?: number; now?: () => string; lookup?: Lookup } = {},
): Promise<Presence> {
  const doFetch = opts.fetchImpl ?? fetch;
  const lookup = opts.lookup ?? systemLookup;
  const timeoutMs = opts.timeoutMs ?? 10_000;
  const checked_at = (opts.now ?? (() => new Date().toISOString()))();
  const base: Presence = {
    source_ref: sourceRef,
    website,
    checked_at,
    status: "error",
    error: null,
    has_website: false,
    https: false,
    mobile_viewport: false,
    booking_hint: false,
    contact_hint: false,
    social_links: [],
    score: 0,
  };
  const headers = { "User-Agent": USER_AGENT, Accept: "text/html,*/*;q=0.5" };
  let origin: string;
  try {
    origin = new URL(website).origin;
  } catch {
    return { ...base, error: "invalid url" };
  }
  // The secure address first, whatever the listing says: "no secure
  // connection" is only said of a site that did not open over https.
  origin = origin.replace(/^http:/, "https:");
  try {
    await assertPublicUrl(`${origin}/`, lookup);
  } catch (e) {
    // A name that does not exist is a site that does not open. Anything else
    // is not a public web address: no request is made at all.
    if (codeOf(e) === "ENOTFOUND") return { ...base, error: "host not found", why: "unreachable" };
    return { ...base, error: "address not public" };
  }
  // Only a host's first page is looked at: an address below it is someone's
  // page on that host, and the look would be at the host's.
  const asked = new URL(website);
  if (asked.pathname !== "/" || asked.search) return { ...base, error: "not a site's first page" };
  let badCertificate = false;
  let slow = false;
  const look = async (origin: string): Promise<Presence | "unreachable"> => {
    try {
      const { res: r } = await publicGet(`${origin}/robots.txt`, doFetch, lookup, { headers }, timeoutMs);
      if (r.ok && !robotsAllowsRoot(await readCapped(r))) {
        const p = { ...base, status: "robots_disallowed" as const, has_website: true, https: origin.startsWith("https:"), why: "refused" as const };
        return { ...p, score: score(p) };
      }
    } catch {
      // No reachable robots.txt: treated as allow (standard behaviour).
    }
    let got: { res: Response; url: string };
    try {
      got = await publicGet(`${origin}/`, doFetch, lookup, { headers }, timeoutMs);
    } catch (e) {
      base.error = e instanceof Error ? `${e.name}: ${e.message}`.slice(0, 160) : "fetch failed";
      // Our own refusal to follow is not a failed connection: no second try.
      if (e instanceof Error && /address not|not a web address|too many redirects/.test(e.message)) return { ...base };
      if (e instanceof Error && CERTIFICATE.test(`${codeOf(e)} ${e.message}`)) badCertificate = true;
      slow = e instanceof Error && e.name === "TimeoutError";
      return "unreachable";
    }
    const { res, url: finalUrl } = got;
    // An answer, if only a refusal or a challenge: what the site is like
    // stays unknown.
    if (res.status !== 200) return { ...base, error: `HTTP ${res.status}`, why: REFUSING.has(res.status) ? "refused" : "unreachable" };
    if (bareHost(finalUrl) !== bareHost(origin)) return { ...base, error: "redirects to another host" };
    const type = res.headers.get("content-type") ?? "";
    if (!type.includes("html")) return { ...base, status: "not_html", has_website: true };
    try {
      const html = await readCapped(res);
      const not = notTheSite(html);
      if (not) return { ...base, error: not };
      const a = analyseHtml(html, finalUrl);
      const p = { ...base, ...a, error: null, status: "ok" as const, has_website: true };
      return { ...p, score: score(p) };
    } catch {
      return { ...base, error: "read failed" };
    }
  };
  // One failed connection is not a finding: https is tried twice before the
  // plain address is looked at and "no secure connection" can be said.
  let seen = await look(origin);
  if (seen === "unreachable") seen = await look(origin);
  if (seen === "unreachable") seen = await look(origin.replace(/^https:/, "http:"));
  if (seen === "unreachable") return { ...base, why: badCertificate ? "certificate" : slow ? "slow" : "unreachable" };
  return badCertificate ? { ...seen, why: "certificate" } : seen;
}
