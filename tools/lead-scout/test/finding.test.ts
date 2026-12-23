import { describe, expect, test } from "bun:test";
import { finding, FINDINGS } from "../src/finding.ts";
import type { Presence } from "../src/schema.ts";

const AT = "2026-12-22T08:00:00.000Z";

const look = (over: Partial<Presence> = {}): Presence => ({
  source_ref: "osm:node/1", website: "https://a.test/", checked_at: AT, status: "ok", error: null, has_website: true,
  https: true, mobile_viewport: true, booking_hint: true, contact_hint: true, social_links: [], score: 4, ...over,
});

const say = (category: string, website: string, l?: Presence) => finding(category, website, l, AT);

describe("the one-sentence finding", () => {
  test("says the listing names no site, and never that there is none", () => {
    expect(say("salon", "")).toStartWith(FINDINGS.no_site_listed);
    expect(FINDINGS.no_site_listed).toStartWith("در نقشه");
  });
  test("carries the day it was measured, in the Persian calendar", () => {
    expect(say("salon", "")).toMatch(/\(.*۱۴۰۵.*\)$/);
  });
  test("a look that failed says only that there was no look", () => {
    for (const status of ["error", "not_html", "robots_disallowed"] as const)
      expect(say("salon", "https://a.test/", look({ status, mobile_viewport: false }))).toStartWith(FINDINGS.not_checked);
  });
  test("why a site was not seen is said when that is itself a fact, and before any gap", () => {
    for (const why of ["unreachable", "slow", "refused", "certificate"] as const)
      expect(say("salon", "https://a.test/", look({ status: "error", why, mobile_viewport: false }))).toStartWith(FINDINGS[why]);
    expect(say("salon", "https://a.test/", look({ why: "certificate", https: false }))).toStartWith(FINDINGS.certificate);
    expect(FINDINGS.unreachable).toContain("از دستگاه ما");
  });
  test("one gap, the phone page first, then the secure connection, then booking", () => {
    const all = { mobile_viewport: false, https: false, booking_hint: false };
    expect(say("salon", "https://a.test/", look(all))).toStartWith(FINDINGS.no_phone_page);
    expect(say("salon", "https://a.test/", look({ https: false, booking_hint: false }))).toStartWith(FINDINGS.no_secure_connection);
    expect(say("salon", "https://a.test/", look({ booking_hint: false }))).toStartWith(FINDINGS.no_booking);
  });
  test("booking is said only of trades that book a time, and nothing when nothing was found", () => {
    expect(say("mobile shop", "https://a.test/", look({ booking_hint: false }))).toBeNull();
    expect(say("salon", "https://a.test/", look())).toBeNull();
    expect(say("salon", "https://a.test/")).toBeNull();
  });
  test("every sentence about a site's page says it was the first page", () => {
    for (const s of [FINDINGS.no_phone_page, FINDINGS.no_secure_connection, FINDINGS.no_booking]) expect(s).toContain("صفحهٔ اول");
  });
});
