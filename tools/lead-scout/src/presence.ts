import { isSocialUrl } from "./normalize.ts";
import type { Presence } from "./schema.ts";
import { USER_AGENT } from "./overpass.ts";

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

const BOOKING_RE = /(نوبت[‌ ]?دهی|رزرو|نوبت آنلاین|دریافت نوبت|booking|appointment|book now|paziresh24|nobat\.ir|doctoreto|drsaina)/i;

/** Pure analysis of a fetched homepage. Never extracts names, phones or emails. */
export function analyseHtml(html: string, finalUrl: string): Pick<Presence, "https" | "mobile_viewport" | "booking_hint" | "social_links"> {
  const https = finalUrl.startsWith("https://");
  const mobile_viewport = /<meta[^>]+name\s*=\s*["']?viewport["']?[^>]*>/i.test(html);
  const booking_hint = BOOKING_RE.test(html);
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
  return { https, mobile_viewport, booking_hint, social_links: [...social].sort() };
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
  opts: { fetchImpl?: typeof fetch; timeoutMs?: number; now?: () => string } = {},
): Promise<Presence> {
  const doFetch = opts.fetchImpl ?? fetch;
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
  try {
    const r = await doFetch(`${origin}/robots.txt`, { headers, redirect: "follow", signal: AbortSignal.timeout(timeoutMs) });
    if (r.ok && !robotsAllowsRoot(await readCapped(r))) {
      const p = { ...base, status: "robots_disallowed" as const, has_website: true, https: origin.startsWith("https:") };
      return { ...p, score: score(p) };
    }
  } catch {
    // No reachable robots.txt: treated as allow (standard behaviour).
  }
  try {
    const res = await doFetch(`${origin}/`, { headers, redirect: "follow", signal: AbortSignal.timeout(timeoutMs) });
    if (!res.ok) return { ...base, error: `HTTP ${res.status}` };
    const type = res.headers.get("content-type") ?? "";
    if (!type.includes("html")) return { ...base, status: "not_html", has_website: true };
    const html = await readCapped(res);
    const a = analyseHtml(html, res.url || `${origin}/`);
    const p = { ...base, ...a, status: "ok" as const, has_website: true };
    return { ...p, score: score(p) };
  } catch (e) {
    return { ...base, error: e instanceof Error ? `${e.name}: ${e.message}`.slice(0, 160) : "fetch failed" };
  }
}
