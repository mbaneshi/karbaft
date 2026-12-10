import { describe, expect, test } from "bun:test";
import { analyseHtml, checkPresence, robotsAllowsRoot, score } from "../src/presence.ts";

describe("robots.txt", () => {
  test("allow by default and with empty Disallow", () => {
    expect(robotsAllowsRoot("")).toBe(true);
    expect(robotsAllowsRoot("User-agent: *\nDisallow:")).toBe(true);
    expect(robotsAllowsRoot("User-agent: *\nDisallow: /admin")).toBe(true);
  });
  test("Disallow: / blocks", () => {
    expect(robotsAllowsRoot("User-agent: *\nDisallow: /")).toBe(false);
  });
  test("a group for our token beats *", () => {
    expect(robotsAllowsRoot("User-agent: *\nDisallow: /\n\nUser-agent: lead-scout\nAllow: /")).toBe(true);
    expect(robotsAllowsRoot("User-agent: lead-scout\nDisallow: /\n\nUser-agent: *\nAllow: /")).toBe(false);
  });
});

describe("analyseHtml", () => {
  const html = `<html><head><meta name="viewport" content="width=device-width"></head>
    <body><a href="https://www.instagram.com/clinic/">ig</a><a href="https://t.me/clinic">tg</a>
    <a href="/x">x</a><p>دریافت نوبت آنلاین</p><p>someone@example.test 09170000000</p></body></html>`;
  test("detects https, viewport, booking and social links only", () => {
    const a = analyseHtml(html, "https://a.test/");
    expect(a).toEqual({
      https: true,
      mobile_viewport: true,
      booking_hint: true,
      social_links: ["instagram.com/clinic", "t.me/clinic"],
    });
    expect(JSON.stringify(a)).not.toContain("example.test");
    expect(JSON.stringify(a)).not.toContain("0917");
  });
  test("score counts five signals", () => {
    expect(score({ has_website: true, https: true, mobile_viewport: true, booking_hint: true, social_links: ["x"] })).toBe(5);
    expect(score({ has_website: false, https: false, mobile_viewport: false, booking_hint: false, social_links: [] })).toBe(0);
  });
});

describe("checkPresence", () => {
  const now = () => "2026-12-10T00:00:00.000Z";
  test("robots disallow stops before the homepage", async () => {
    const calls: string[] = [];
    const fake = (async (url: string | URL | Request) => {
      calls.push(String(url));
      return new Response("User-agent: *\nDisallow: /", { status: 200 });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now });
    expect(p.status).toBe("robots_disallowed");
    expect(calls).toEqual(["https://a.test/robots.txt"]);
  });
  test("homepage only, generic user agent", async () => {
    const calls: { url: string; ua: string | null }[] = [];
    const fake = (async (url: string | URL | Request, init?: RequestInit) => {
      calls.push({ url: String(url), ua: new Headers(init?.headers).get("user-agent") });
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return new Response('<meta name="viewport" content="x">', { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/deep/page", { fetchImpl: fake, now });
    expect(calls.map((c) => c.url)).toEqual(["https://a.test/robots.txt", "https://a.test/"]);
    expect(calls[0]!.ua).toStartWith("lead-scout/");
    expect(p.status).toBe("ok");
    expect(p.mobile_viewport).toBe(true);
  });
  test("network failure is recorded, not thrown", async () => {
    const fake = (async () => {
      throw new Error("boom");
    }) as unknown as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now });
    expect(p.status).toBe("error");
    expect(p.score).toBe(0);
  });
});
