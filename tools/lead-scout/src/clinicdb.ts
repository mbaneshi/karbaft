import { Database } from "bun:sqlite";
import { CATEGORY, cleanText, cleanWebsite, normalizePhone } from "./normalize.ts";
import { OPEN_SOURCES, checkSources, type Permission } from "./policy.ts";
import { BusinessRow } from "./schema.ts";

/**
 * Reader for the founder's private `find-clinic` SQLite database. It selects only
 * public business facts; `status`, `notes` and mobile numbers are never read.
 */

/** `clinics.kind` values that mean a dental practice (find-clinic `classifyKind`: clinic, office). */
export const DEFAULT_KINDS: string[] = ["clinic", "office"];

export interface ClinicRecord {
  id: number;
  name: string;
  name_en: string | null;
  kind: string;
  city: string;
  province: string | null;
  address: string | null;
  website: string | null;
  instagram: string | null;
  lat: number | null;
  lon: number | null;
  updated_at: string;
}

export interface ClinicDbOptions {
  city?: string;
  province?: string;
  kinds?: string[];
  /** CRM category for the rows (default: the dental category; the find-clinic database holds dental clinics). */
  category?: string;
  /** Recorded written permissions for sources that are not open (see policy.ts). */
  permissions?: Permission[];
}

export interface ClinicDbResult {
  rows: BusinessRow[];
  skipped: {
    no_name: number;
    other_kind: number;
    /** Rows left out because a recorded source is neither open nor permitted. */
    restricted: number;
    /** Rows left out because they name no source at all (fail closed). */
    no_provenance: number;
  };
  /** How many rows each blocked source held back (a row with two blocked sources counts in both). */
  restricted_by_source: Record<string, number>;
  mobile_only: number;
}

/** SQLite `datetime('now')` is "YYYY-MM-DD HH:MM:SS" in UTC. */
function toIso(s: string): string {
  const m = /^(\d{4}-\d{2}-\d{2})[ T](\d{2}:\d{2}:\d{2})/.exec(s ?? "");
  const d = new Date(m ? `${m[1]}T${m[2]}Z` : (s ?? ""));
  return (Number.isNaN(d.getTime()) ? new Date() : d).toISOString();
}

export function clinicToRow(
  c: ClinicRecord,
  phones: string[],
  sources: string[],
  extra: { category?: string; used?: Permission[] } = {},
): BusinessRow | null {
  const name = cleanText(c.name);
  if (!name) return null;
  let phone = "";
  for (const p of phones) {
    const n = normalizePhone(p);
    if (n.kind === "landline" && n.e164) {
      phone = n.e164;
      break;
    }
  }
  const nameEn = cleanText(c.name_en);
  const insta = cleanText(c.instagram);
  const notes = [
    nameEn ? `name_en=${nameEn}` : "",
    insta ? `instagram=${insta}` : "",
    c.lat !== null && c.lon !== null ? `lat=${c.lat}; lon=${c.lon}` : "",
  ]
    .filter(Boolean)
    .join("; ");
  const upstream = [...new Set(sources.map((x) => x.trim()).filter(Boolean))].sort();
  const restrictions = [
    upstream.length ? `find-clinic export; upstream: ${upstream.join(", ")}` : "find-clinic export",
    ...upstream.map((u) => OPEN_SOURCES[u.toLowerCase()] ?? ""),
    ...(extra.used ?? []).map((p) => `permission: ${p.source}=${p.reference}`),
  ]
    .filter(Boolean)
    .join("; ");
  return BusinessRow.parse({
    name,
    category: extra.category ?? CATEGORY,
    city: cleanText(c.city),
    district: "",
    address: cleanText(c.address),
    website: cleanWebsite(c.website ?? undefined),
    phone,
    source: "import",
    source_ref: `find-clinic:${c.id}`,
    collected_at: toIso(c.updated_at),
    verification: "unverified",
    usage_restrictions: restrictions,
    notes,
  });
}

export function readClinicRows(dbPath: string, opts: ClinicDbOptions = {}): ClinicDbResult {
  const kinds = new Set(opts.kinds ?? DEFAULT_KINDS);
  const db = new Database(dbPath, { readonly: true });
  try {
    const where: string[] = [];
    const params: string[] = [];
    if (opts.city) {
      where.push("city = ?");
      params.push(opts.city);
    }
    if (opts.province) {
      where.push("province = ?");
      params.push(opts.province);
    }
    const sql =
      "SELECT id, name, name_en, kind, city, province, address, website, instagram, lat, lon, updated_at FROM clinics" +
      (where.length ? ` WHERE ${where.join(" AND ")}` : "") +
      " ORDER BY id";
    const clinics = db.query<ClinicRecord, string[]>(sql).all(...params);
    const phoneQ = db.query<{ phone: string }, [number]>("SELECT phone FROM clinic_phones WHERE clinic_id = ? ORDER BY phone");
    const srcQ = db.query<{ source: string }, [number]>("SELECT DISTINCT source FROM source_records WHERE clinic_id = ? ORDER BY source");
    const res: ClinicDbResult = {
      rows: [],
      skipped: { no_name: 0, other_kind: 0, restricted: 0, no_provenance: 0 },
      restricted_by_source: {},
      mobile_only: 0,
    };
    for (const c of clinics) {
      if (!kinds.has(c.kind)) {
        res.skipped.other_kind++;
        continue;
      }
      const sources = srcQ.all(c.id).map((s) => s.source);
      const check = checkSources(sources, opts.permissions ?? []);
      if (check.noProvenance) {
        res.skipped.no_provenance++;
        continue;
      }
      if (!check.ok) {
        res.skipped.restricted++;
        for (const b of check.blocked) res.restricted_by_source[b] = (res.restricted_by_source[b] ?? 0) + 1;
        continue;
      }
      const phones = phoneQ.all(c.id).map((p) => p.phone);
      const row = clinicToRow(c, phones, sources, { ...(opts.category ? { category: opts.category } : {}), used: check.used });
      if (!row) {
        res.skipped.no_name++;
        continue;
      }
      if (phones.length > 0 && !row.phone) res.mobile_only++;
      res.rows.push(row);
    }
    return res;
  } finally {
    db.close();
  }
}
