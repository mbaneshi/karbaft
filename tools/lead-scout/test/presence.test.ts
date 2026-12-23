import { describe, expect, test } from "bun:test";
import { analyseHtml, assertPublicUrl, checkPresence, isPublicAddress, robotsAllowsRoot, score } from "../src/presence.ts";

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
      contact_hint: false,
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

/** Enough visible text for a page to count as a page. */
const WORDS = `<p>${"متن صفحهٔ نمونه برای آزمون. ".repeat(12)}</p>`;

describe("checkPresence", () => {
  const now = () => "2026-12-10T00:00:00.000Z";
  const lookup = async () => ["93.184.216.34"];
  test("robots disallow stops before the homepage", async () => {
    const calls: string[] = [];
    const fake = (async (url: string | URL | Request) => {
      calls.push(String(url));
      return new Response("User-agent: *\nDisallow: /", { status: 200 });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect(p.status).toBe("robots_disallowed");
    expect(calls).toEqual(["https://a.test/robots.txt"]);
  });
  test("homepage only, generic user agent", async () => {
    const calls: { url: string; ua: string | null }[] = [];
    const fake = (async (url: string | URL | Request, init?: RequestInit) => {
      calls.push({ url: String(url), ua: new Headers(init?.headers).get("user-agent") });
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return new Response(`<meta name="viewport" content="x">${WORDS}`, { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect(calls.map((c) => c.url)).toEqual(["https://a.test/robots.txt", "https://a.test/"]);
    expect(calls[0]!.ua).toStartWith("lead-scout/");
    expect(p.status).toBe("ok");
    expect(p.mobile_viewport).toBe(true);
  });
  test("a site listed as http is judged over https when it opens there", async () => {
    const fake = (async (url: string | URL | Request) => {
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return new Response(WORDS, { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "http://a.test/", { fetchImpl: fake, now, lookup });
    expect([p.status, p.https]).toEqual(["ok", true]);
  });
  test("a site that does not open over https is read over http", async () => {
    const fake = (async (url: string | URL | Request) => {
      if (String(url).startsWith("https:")) throw new TypeError("connection refused");
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return new Response(WORDS, { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect([p.status, p.https, p.error]).toEqual(["ok", false, null]);
  });
  test("one failed https then a good one is not a missing secure connection", async () => {
    let failed = false;
    const fake = (async (url: string | URL | Request) => {
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      if (!failed) {
        failed = true;
        throw new TypeError("connection reset");
      }
      return new Response(WORDS, { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect([p.status, p.https]).toEqual(["ok", true]);
  });
  test("a refusal from the site is an error, with no second try", async () => {
    const calls: string[] = [];
    const fake = (async (url: string | URL | Request) => {
      calls.push(String(url));
      return new Response("", { status: 403 });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect([p.status, p.error]).toEqual(["error", "HTTP 403"]);
    expect(calls.some((u) => u.startsWith("http:"))).toBe(false);
  });
  test("network failure is recorded, not thrown", async () => {
    const fake = (async () => {
      throw new Error("boom");
    }) as unknown as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect(p.status).toBe("error");
    expect(p.score).toBe(0);
  });
});

describe("only public sites are read", () => {
  const now = () => "2026-12-10T00:00:00.000Z";
  const page = () => new Response("<form>", { status: 200, headers: { "content-type": "text/html" } });

  test("private, local and reserved addresses are not public", () => {
    for (const ip of ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fd00::1", "fe80::1", "::ffff:10.0.0.1"])
      expect(isPublicAddress(ip)).toBe(false);
    for (const ip of ["93.184.216.34", "185.143.233.1", "2a01:4f8::1"]) expect(isPublicAddress(ip)).toBe(true);
  });
  test("addresses with a login, a port or another scheme are refused", async () => {
    const lookup = async () => ["93.184.216.34"];
    for (const url of ["ftp://a.test/", "http://u:p@a.test/", "http://a.test:8080/", "file:///etc/passwd"])
      expect(assertPublicUrl(url, lookup)).rejects.toThrow();
  });
  test("a site on a private address is never requested", async () => {
    let calls = 0;
    const fake = (async () => {
      calls++;
      return page();
    }) as unknown as typeof fetch;
    for (const [site, ips] of [
      ["http://192.168.1.10/", ["192.168.1.10"]],
      ["https://intranet.test/", ["10.0.0.5"]],
      ["https://mixed.test/", ["93.184.216.34", "127.0.0.1"]],
    ] as const) {
      const p = await checkPresence("osm:node/1", site, { fetchImpl: fake, now, lookup: async () => [...ips] });
      expect(p.status).toBe("error");
      expect(p.error).toBe("address not public");
    }
    expect(calls).toBe(0);
  });
  test("a redirect to a private address stops there", async () => {
    const calls: string[] = [];
    const fake = (async (url: string | URL | Request) => {
      calls.push(String(url));
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return new Response("", { status: 302, headers: { location: "http://inside.test/admin" } });
    }) as typeof fetch;
    const lookup = async (host: string) => (host === "inside.test" ? ["10.0.0.5"] : ["93.184.216.34"]);
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect(p.status).toBe("error");
    expect(calls).toEqual(["https://a.test/robots.txt", "https://a.test/"]);
  });
  test("a redirect to a page on the same host is followed and judged at its final address", async () => {
    const fake = (async (url: string | URL | Request) => {
      const u = String(url);
      if (u.endsWith("/robots.txt")) return new Response(`${WORDS}`, { status: 404 });
      if (u === "http://a.test/") return new Response(`${WORDS}`, { status: 301, headers: { location: "https://www.a.test/" } });
      return new Response(`<a href="tel:0">x</a>${WORDS}`, { status: 200, headers: { "content-type": "text/html" } });
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "http://a.test/", { fetchImpl: fake, now, lookup: async () => ["93.184.216.34"] });
    expect(p.status).toBe("ok");
    expect(p.https).toBe(true);
    expect(p.contact_hint).toBe(true);
  });
});

describe("what is not the business's own first page is never judged", () => {
  const now = () => "2026-12-10T00:00:00.000Z";
  const lookup = async () => ["93.184.216.34"];
  const page = (body: string, status = 200) => new Response(body, { status, headers: { "content-type": "text/html" } });
  const check = (home: () => Response, website = "https://a.test/") => {
    const fake = (async (url: string | URL | Request) => {
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      return home();
    }) as typeof fetch;
    return checkPresence("osm:node/1", website, { fetchImpl: fake, now, lookup });
  };
  test("an address below the first page, or with a query", async () => {
    for (const site of ["https://a.test/clinic", "https://a.test/?id=1"]) {
      expect((await check(() => page(WORDS), site)).status).toBe("error");
    }
  });
  test("an answer other than 200, a self-refreshing page and a nearly empty one", async () => {
    for (const home of [() => page(WORDS, 202), () => page(`<meta http-equiv="refresh" content="0">${WORDS}`), () => page("<p>parked</p>")]) {
      expect((await check(home)).status).toBe("error");
    }
  });
  test("a redirect to another host", async () => {
    const fake = (async (url: string | URL | Request) => {
      if (String(url).endsWith("/robots.txt")) return new Response("", { status: 404 });
      if (String(url) === "https://a.test/") return new Response("", { status: 302, headers: { location: "https://parking.test/" } });
      return page(WORDS);
    }) as typeof fetch;
    const p = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl: fake, now, lookup });
    expect([p.status, p.error]).toEqual(["error", "redirects to another host"]);
  });
  test("booking is found in either spelling", () => {
    for (const words of ["نوبت‌گیری", "نوبت\u200cدهي", "نوبت&zwnj;گيري"]) {
      expect(analyseHtml(`<p>${words}</p>`, "https://a.test/").booking_hint).toBe(true);
    }
  });
});

describe("why a site was not seen", () => {
  const lookup = async () => ["93.184.216.34"];
  const failing = (make: () => Error) => (async () => { throw make(); }) as unknown as typeof fetch;
  const why = async (fetchImpl: typeof fetch, find = lookup) =>
    (await checkPresence("osm:node/1", "https://a.test/", { fetchImpl, lookup: find })).why;
  const coded = (code: string) => Object.assign(new Error(code), { code });

  test("a name that does not exist, or a connection that fails, does not open", async () => {
    expect(await why(failing(() => new Error("x")), async () => { throw coded("ENOTFOUND"); })).toBe("unreachable");
    expect(await why(failing(() => coded("ECONNREFUSED")))).toBe("unreachable");
    // Our own name server failing says nothing about the site.
    expect(await why(failing(() => new Error("x")), async () => { throw coded("EAI_AGAIN"); })).toBeUndefined();
  });
  test("too slow, a bad certificate and a refusal are each their own", async () => {
    expect(await why(failing(() => Object.assign(new Error("timed out"), { name: "TimeoutError" })))).toBe("slow");
    expect(await why(failing(() => coded("CERT_HAS_EXPIRED")))).toBe("certificate");
    for (const [status, is] of [[403, "refused"], [429, "refused"], [503, "refused"], [500, "unreachable"], [404, "unreachable"]] as const)
      expect(await why((async () => new Response("", { status })) as unknown as typeof fetch)).toBe(is);
  });
  test("a plain address that opens still keeps the certificate error", async () => {
    const page = `<html><body>${"متن سایت ".repeat(60)}</body></html>`;
    const fetchImpl = (async (url: string) => {
      if (url.startsWith("https:")) throw coded("UNABLE_TO_VERIFY_LEAF_SIGNATURE");
      return new Response(page, { headers: { "content-type": "text/html" } });
    }) as unknown as typeof fetch;
    const seen = await checkPresence("osm:node/1", "https://a.test/", { fetchImpl, lookup });
    expect([seen.status, seen.https, seen.why]).toEqual(["ok", false, "certificate"]);
  });
});
