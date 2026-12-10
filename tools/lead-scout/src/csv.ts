import { CSV_COLUMNS, type BusinessRow } from "./schema.ts";

export function csvField(v: string): string {
  // Neutralise spreadsheet formula injection, then RFC 4180 quoting.
  const safe = /^[=+\-@\t\r]/.test(v) && !/^\+\d/.test(v) ? `'${v}` : v;
  return /[",\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
}

/** CRM import CSV: header + one line per business; contact columns stay empty. */
export function toCsv(rows: BusinessRow[]): string {
  const lines = [CSV_COLUMNS.join(",")];
  for (const r of rows) {
    const rec = r as unknown as Record<string, string | undefined>;
    lines.push(CSV_COLUMNS.map((c) => csvField(rec[c] ?? "")).join(","));
  }
  return `${lines.join("\r\n")}\r\n`;
}

/** Minimal RFC 4180 parser (used by tests and to re-read a manual CSV). */
export function parseCsv(text: string): string[][] {
  const out: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i]!;
    if (quoted) {
      if (ch === '"') {
        if (text[i + 1] === '"') {
          field += '"';
          i++;
        } else quoted = false;
      } else field += ch;
    } else if (ch === '"') quoted = true;
    else if (ch === ",") {
      row.push(field);
      field = "";
    } else if (ch === "\n" || ch === "\r") {
      if (ch === "\r" && text[i + 1] === "\n") i++;
      row.push(field);
      out.push(row);
      row = [];
      field = "";
    } else field += ch;
  }
  if (field !== "" || row.length) {
    row.push(field);
    out.push(row);
  }
  return out;
}
