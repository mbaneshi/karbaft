/**
 * What to look for (industry) and where (area), as data. Adding a trade or a
 * region is one entry here, not a change to the query builder, the exporter or
 * the CLI. The CRM only sees `category` as free text, so it needs no change.
 *
 * Selectors are OpenStreetMap tags. Coverage of Iranian offices in OSM is
 * uneven, so a query that finds few rows says little about the market; the
 * tags below have not been checked against the live Overpass service.
 */

export interface IndustryProfile {
  id: string;
  /** The CRM `category` value on every row of this industry. */
  category: string;
  /** Overpass statements without the area suffix; the builder adds `(area.<id>)`. */
  selectors: string[];
}

/**
 * A Persian name pattern that also matches names typed with the Arabic letters
 * (ي for ی, ك for ک). Alternation, not a class, so it does not depend on how
 * the regex engine reads multi-byte characters.
 */
const fa = (pattern: string) => pattern.replace(/ی/g, "(ی|ي)").replace(/ک/g, "(ک|ك)");

export const INDUSTRIES = {
  dental: {
    id: "dental",
    category: "dental clinic",
    selectors: ['nwr["amenity"="dentist"]', 'nwr["healthcare"="dentist"]'],
  },
  surveying: {
    id: "surveying",
    category: "surveying office",
    selectors: ['nwr["office"="surveyor"]', `nwr["name"~"${fa("نقشه.?برداری")}"]`],
  },
  engineering: {
    id: "engineering",
    category: "engineering office",
    selectors: ['nwr["office"="engineer"]', `nwr["name"~"${fa("مهندسین مشاور|دفتر مهندسی")}"]`],
  },
  salon: {
    id: "salon",
    category: "salon",
    selectors: ['nwr["shop"="hairdresser"]', 'nwr["shop"="beauty"]'],
  },
  restaurant: {
    id: "restaurant",
    category: "restaurant",
    selectors: ['nwr["amenity"="restaurant"]'],
  },
  law: {
    id: "law",
    category: "law office",
    selectors: ['nwr["office"="lawyer"]', `nwr["name"~"${fa("دفتر وکالت|موسسه حقوقی|مؤسسه حقوقی")}"]`],
  },
  "mobile-shop": {
    id: "mobile-shop",
    category: "mobile shop",
    selectors: ['nwr["shop"="mobile_phone"]'],
  },
  handicrafts: {
    id: "handicrafts",
    category: "handicrafts shop",
    selectors: [`nwr["name"~"${fa("صنایع.?دستی")}"]`],
  },
} as const satisfies Record<string, IndustryProfile>;

export type IndustryId = keyof typeof INDUSTRIES;
export const DEFAULT_INDUSTRY: IndustryId = "dental";

export function industryOf(id: string): IndustryProfile | undefined {
  return Object.hasOwn(INDUSTRIES, id) ? INDUSTRIES[id as IndustryId] : undefined;
}

export interface Area {
  id: string;
  /** An Overpass statement that defines the area set `.<id>`. */
  define: string;
}

export const AREAS = {
  fars: {
    id: "fars",
    define: 'area["boundary"="administrative"]["admin_level"="4"]["name:en"~"^Fars( Province)?$"]->.fars;',
  },
} as const satisfies Record<string, Area>;

export const DEFAULT_AREA = "fars";

export function areaOf(id: string): Area | undefined {
  return Object.hasOwn(AREAS, id) ? AREAS[id as keyof typeof AREAS] : undefined;
}
