import type { BusinessRow, Extra, OverpassElement } from "./schema.ts";

export const CATEGORY = "dental clinic";
export const OSM_USAGE = "ODbL: attribution required (© OpenStreetMap contributors)";

/** Rough box around the city of Shiraz, used when `addr:city` is missing. */
export const SHIRAZ_BBOX = { south: 29.5, north: 29.8, west: 52.35, east: 52.7 } as const;

const FA_DIGITS = "۰۱۲۳۴۵۶۷۸۹";
const AR_DIGITS = "٠١٢٣٤٥٦٧٨٩";

/** Persian/Arabic digits → ASCII; Arabic yeh/kaf → Persian; collapse spaces. */
export function cleanText(s: string | undefined | null): string {
  if (!s) return "";
  let out = "";
  for (const ch of s) {
    const fa = FA_DIGITS.indexOf(ch);
    const ar = AR_DIGITS.indexOf(ch);
    if (fa >= 0) out += String(fa);
    else if (ar >= 0) out += String(ar);
    else if (ch === "ي" || ch === "ى") out += "ی";
    else if (ch === "ك") out += "ک";
    else out += ch;
  }
  return out.replace(/‌+/g, "‌").replace(/\s+/g, " ").trim();
}

export type PhoneKind = "landline" | "mobile" | "invalid";

/**
 * Normalise one Iranian number to E.164 (+98…). Mobile numbers (9xx) are
 * classified so callers can drop them: on a map listing they are usually a
 * practitioner's personal phone, not the business line.
 */
export function normalizePhone(raw: string): { e164: string | null; kind: PhoneKind } {
  let d = cleanText(raw).replace(/[^\d+]/g, "");
  if (d.startsWith("+98")) d = d.slice(3);
  else if (d.startsWith("0098")) d = d.slice(4);
  else if (d.startsWith("98") && d.length === 12) d = d.slice(2);
  if (d.startsWith("0")) d = d.slice(1);
  if (!/^\d{10}$/.test(d)) return { e164: null, kind: "invalid" };
  if (d.startsWith("9")) return { e164: `+98${d}`, kind: "mobile" };
  return { e164: `+98${d}`, kind: "landline" };
}

/** First business landline among OSM phone values (`;`-separated). */
export function pickBusinessPhone(...values: (string | undefined)[]): string {
  for (const v of values) {
    if (!v) continue;
    for (const part of v.split(/[;,/]/)) {
      const p = normalizePhone(part);
      if (p.kind === "landline" && p.e164) return p.e164;
    }
  }
  return "";
}

const SOCIAL_HOSTS = ["instagram.com", "t.me", "telegram.me", "facebook.com", "wa.me", "linkedin.com", "aparat.com", "eitaa.com", "rubika.ir", "ble.ir", "x.com", "twitter.com"];

export function isSocialUrl(url: string): boolean {
  try {
    const h = new URL(url).hostname.replace(/^www\./, "");
    return SOCIAL_HOSTS.some((s) => h === s || h.endsWith(`.${s}`));
  } catch {
    return false;
  }
}

/** Normalise a website: add a scheme, drop social-network URLs (not a website). */
export function cleanWebsite(raw: string | undefined): string {
  const s = cleanText(raw);
  if (!s) return "";
  const withScheme = /^https?:\/\//i.test(s) ? s : `https://${s}`;
  try {
    const u = new URL(withScheme);
    if (isSocialUrl(u.href)) return "";
    return u.href;
  } catch {
    return "";
  }
}

/** Domain key for dedupe: lowercase host without `www.`. */
export function domainOf(url: string): string {
  try {
    return new URL(url).hostname.toLowerCase().replace(/^www\./, "");
  } catch {
    return "";
  }
}

export function inShiraz(lat: number | null, lon: number | null): boolean {
  if (lat === null || lon === null) return false;
  const b = SHIRAZ_BBOX;
  return lat >= b.south && lat <= b.north && lon >= b.west && lon <= b.east;
}

const SHIRAZ_NAMES = new Set(["شیراز", "شهر شیراز", "shiraz"]);

/** City from `addr:city` (normalised), else Shiraz by position, else empty. */
export function cityOf(tags: Record<string, string>, lat: number | null, lon: number | null): string {
  const raw = cleanText(tags["addr:city"]).replace(/^شهر\s+/, "");
  if (raw) return SHIRAZ_NAMES.has(raw.toLowerCase()) ? "شیراز" : raw;
  return inShiraz(lat, lon) ? "شیراز" : "";
}

export function addressOf(tags: Record<string, string>): string {
  const full = cleanText(tags["addr:full"]);
  if (full) return full;
  const parts = [
    tags["addr:street"],
    tags["addr:place"],
    tags["addr:housename"],
    tags["addr:housenumber"] ? `پلاک ${tags["addr:housenumber"]}` : undefined,
    tags["addr:unit"] ? `واحد ${tags["addr:unit"]}` : undefined,
  ]
    .map(cleanText)
    .filter(Boolean);
  return parts.join("، ");
}

export function osmRef(el: Pick<OverpassElement, "type" | "id">): string {
  return `osm:${el.type}/${el.id}`;
}

export function socialLinksOf(tags: Record<string, string>): string[] {
  const out: string[] = [];
  const ig = cleanText(tags["contact:instagram"] ?? tags["instagram"]);
  if (ig) out.push(/^https?:/.test(ig) ? ig : `https://instagram.com/${ig.replace(/^@/, "")}`);
  const tg = cleanText(tags["contact:telegram"]);
  if (tg) out.push(/^https?:/.test(tg) ? tg : `https://t.me/${tg.replace(/^@/, "")}`);
  const fb = cleanText(tags["contact:facebook"]);
  if (fb) out.push(/^https?:/.test(fb) ? fb : `https://facebook.com/${fb}`);
  const site = cleanText(tags["website"] ?? tags["contact:website"]);
  if (site && isSocialUrl(/^https?:/.test(site) ? site : `https://${site}`)) out.push(site);
  return [...new Set(out)];
}

export interface Normalised {
  row: BusinessRow;
  extra: Extra & { social_links: string[] };
}

/**
 * OSM element → CRM business row. Returns null for unnamed elements.
 * Deliberately ignored tags: `mobile`, `email`, `operator` (likely personal),
 * and mobile numbers in `phone`.
 */
export function normaliseOsm(el: OverpassElement, collectedAt: string, category: string = CATEGORY): Normalised | null {
  const tags = el.tags ?? {};
  const nameFa = cleanText(tags["name:fa"] ?? tags["name"]) || null;
  const nameEn = cleanText(tags["name:en"]) || null;
  const name = nameFa ?? nameEn;
  if (!name) return null;
  const lat = el.lat ?? el.center?.lat ?? null;
  const lon = el.lon ?? el.center?.lon ?? null;
  const city = cityOf(tags, lat, lon);
  const district = cleanText(tags["addr:district"] ?? tags["addr:suburb"] ?? tags["addr:neighbourhood"]);
  // The first of the two that is a site of its own: a social link in one must
  // not hide the real site in the other.
  const website = cleanWebsite(tags["website"]) || cleanWebsite(tags["contact:website"]);
  const phone = pickBusinessPhone(tags["phone"], tags["contact:phone"]);
  const ref = osmRef(el);
  const notes = [nameEn && nameEn !== name ? `name_en=${nameEn}` : "", lat !== null && lon !== null ? `lat=${lat.toFixed(6)} lon=${lon.toFixed(6)}` : ""]
    .filter(Boolean)
    .join("; ");
  return {
    row: {
      name,
      category,
      city,
      district,
      address: addressOf(tags),
      website,
      phone,
      source: "osm",
      source_ref: ref,
      collected_at: collectedAt,
      verification: "unverified",
      usage_restrictions: OSM_USAGE,
      notes,
    },
    extra: {
      source_ref: ref,
      name_fa: nameFa,
      name_en: nameEn,
      lat,
      lon,
      in_shiraz: city === "شیراز",
      social_links: socialLinksOf(tags),
    },
  };
}

/** Key for name+city matching: strips spacing, ZWNJ, punctuation and common prefixes. */
export function nameKey(name: string): string {
  return cleanText(name)
    .toLowerCase()
    .replace(/[‌\s\-_.()،,:«»"'|]+/g, "")
    .replace(/^(مطب|کلینیک|درمانگاه)/, "")
    .replace(/(دندانپزشکی|دندانپزشک|دندان)/g, "")
    .replace(/دکتر/g, "");
}
