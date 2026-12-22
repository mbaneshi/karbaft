import { OSM_USAGE } from "./normalize.ts";

/**
 * Which upstream sources may flow into a CRM import. Fail closed: a source that
 * is not listed here is blocked, and so is a row with no recorded source. A
 * blocked source is let through only by a permission that the person running
 * the tool records on the command line, with a reference to the written grant.
 *
 * Why whole rows: find-clinic merges records from several sources into one row
 * and keeps no per-field origin, so a restricted source cannot be peeled off.
 */

/**
 * Sources that are open to reuse, and the sentence that goes in `usage_restrictions`.
 * Overture Maps is left out on purpose: the README rule is that a directory is not
 * used until its licence is verified and written down. Once that is done, add it
 * here, or record the check per run with `--permission overture=<reference>`.
 */
export const OPEN_SOURCES: Record<string, string> = {
  osm: OSM_USAGE,
};

export interface Permission {
  source: string;
  reference: string;
}

export const normaliseSource = (s: string): string => s.trim().toLowerCase();

/** `--permission <source>=<reference>` values. Throws an Error that names the problem, never the value. */
export function parsePermissions(args: string[]): Permission[] {
  return args.map((raw) => {
    const i = raw.indexOf("=");
    const source = i > 0 ? normaliseSource(raw.slice(0, i)) : "";
    const reference = i > 0 ? raw.slice(i + 1).trim() : "";
    if (!source || !reference) throw new Error("a permission must be <source>=<reference>, both non-empty");
    if (/[\r\n]/.test(reference)) throw new Error("a permission reference must be one line");
    if (Object.hasOwn(OPEN_SOURCES, source)) throw new Error("that source is already open; no permission is needed");
    return { source, reference };
  });
}

export interface SourceCheck {
  ok: boolean;
  /** Recorded sources that are neither open nor permitted. */
  blocked: string[];
  /** The row names no source at all. */
  noProvenance: boolean;
  /** Permissions that this row relied on. */
  used: Permission[];
}

export function checkSources(sources: string[], permissions: Permission[]): SourceCheck {
  const seen = [...new Set(sources.map(normaliseSource).filter(Boolean))].sort();
  if (seen.length === 0) return { ok: false, blocked: [], noProvenance: true, used: [] };
  const used: Permission[] = [];
  const blocked: string[] = [];
  for (const s of seen) {
    if (Object.hasOwn(OPEN_SOURCES, s)) continue;
    const p = permissions.find((x) => x.source === s);
    if (p) used.push(p);
    else blocked.push(s);
  }
  return { ok: blocked.length === 0, blocked, noProvenance: false, used };
}
