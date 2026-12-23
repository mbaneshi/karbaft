import { z } from "zod";

/**
 * CRM import contract (CRM v1 spec, crm_business + optional crm_contact).
 * Column order is the CSV header order. lead-scout never fills contact
 * columns: discovery collects business-level data only.
 */
export const BUSINESS_COLUMNS = [
  "name",
  "category",
  "city",
  "district",
  "address",
  "website",
  "phone",
  "source",
  "source_ref",
  "collected_at",
  "verification",
  "usage_restrictions",
  "notes",
] as const;

export const CONTACT_COLUMNS = [
  "contact_name",
  "contact_role",
  "contact_phone",
  "contact_email",
  "contact_source",
  "contact_consent",
] as const;

export const CSV_COLUMNS = [...BUSINESS_COLUMNS, ...CONTACT_COLUMNS] as const;

export const Source = z.enum(["osm", "directory", "website", "manual", "import"]);
export const Verification = z.enum(["unverified", "verified", "rejected"]);

export const BusinessRow = z.object({
  name: z.string().min(1),
  category: z.string().min(1),
  city: z.string(),
  district: z.string(),
  address: z.string(),
  website: z.string(),
  phone: z.string(),
  source: Source,
  source_ref: z.string().min(1),
  collected_at: z.string().datetime(),
  verification: Verification,
  usage_restrictions: z.string(),
  notes: z.string(),
});
export type BusinessRow = z.infer<typeof BusinessRow>;

/** Extra facts that are not CRM columns: kept in the JSON report only. */
export const Extra = z.object({
  source_ref: z.string(),
  name_fa: z.string().nullable(),
  name_en: z.string().nullable(),
  lat: z.number().nullable(),
  lon: z.number().nullable(),
  in_shiraz: z.boolean(),
});
export type Extra = z.infer<typeof Extra>;

// ---- Overpass API response (only what we read) ----
export const OverpassElement = z.object({
  type: z.enum(["node", "way", "relation"]),
  id: z.number().int(),
  lat: z.number().optional(),
  lon: z.number().optional(),
  center: z.object({ lat: z.number(), lon: z.number() }).optional(),
  tags: z.record(z.string()).optional(),
});
export type OverpassElement = z.infer<typeof OverpassElement>;

export const OverpassResponse = z.object({
  osm3s: z.object({ timestamp_osm_base: z.string().optional() }).passthrough().optional(),
  elements: z.array(OverpassElement),
});
export type OverpassResponse = z.infer<typeof OverpassResponse>;

// ---- Digital presence (qualification step, separate from discovery) ----
export const Presence = z.object({
  source_ref: z.string(),
  website: z.string(),
  checked_at: z.string().datetime(),
  status: z.enum(["ok", "robots_disallowed", "error", "not_html"]),
  error: z.string().nullable(),
  has_website: z.boolean(),
  https: z.boolean(),
  mobile_viewport: z.boolean(),
  booking_hint: z.boolean(),
  /** A way to call, write or ask on the page; the value itself is never kept. */
  contact_hint: z.boolean().default(false),
  social_links: z.array(z.string()),
  /** Why the site could not be seen as it should, when that is itself a fact. */
  why: z.enum(["unreachable", "slow", "refused", "certificate"]).optional(),
  score: z.number().int().min(0).max(5),
});
export type Presence = z.infer<typeof Presence>;
