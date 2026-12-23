import type { Presence } from "./schema.ts";

/**
 * One plain sentence about a business's site, for a person to read before
 * calling: chosen by rule, only from what was measured, with the date. No
 * judgment on the business, no model.
 */

/** Trades whose customers book a time, so a missing way to book is worth saying. */
const BOOKS_TIMES = new Set(["dental clinic", "salon", "law office"]);

export const FINDINGS = {
  no_site_listed: "در نقشه نشانی سایتی برایش ثبت نشده است",
  not_checked: "نشانی سایت دارد، ولی بررسی سایت انجام نشد",
  unreachable: "سایت دارد، ولی از دستگاه ما باز نشد (شاید از جای دیگر باز شود)",
  slow: "سایت دارد، ولی از دستگاه ما در ده ثانیه باز نشد",
  certificate: "سایت دارد، ولی گواهی امنیتی آن برای ما معتبر نبود",
  refused: "سایت دارد، ولی اجازهٔ بررسی خودکار نداد",
  no_phone_page: "سایت دارد، ولی صفحهٔ اول آن برای نمایش روی گوشی تنظیم نشده است",
  no_secure_connection: "سایت دارد، ولی صفحهٔ اول آن اتصال امن (قفل مرورگر) ندارد",
  no_booking: "سایت دارد، ولی در صفحهٔ اول آن راهی برای گرفتن نوبت آنلاین ندیدیم",
} as const;

const JALALI = new Intl.DateTimeFormat("fa-IR-u-ca-persian", { timeZone: "Asia/Tehran", year: "numeric", month: "long", day: "numeric" });

/**
 * The finding and the day it was measured; `null` when the look showed none of
 * these gaps. `listedAt` dates a listing that names no site.
 */
export function finding(category: string, website: string, look: Presence | undefined, listedAt: string): string | null {
  const said = (sentence: string, at: string) => `${sentence} (${JALALI.format(new Date(at))})`;
  if (!website) return said(FINDINGS.no_site_listed, listedAt);
  if (!look) return null;
  if (look.why) return said(FINDINGS[look.why], look.checked_at);
  if (look.status !== "ok") return said(FINDINGS.not_checked, look.checked_at);
  const code = !look.mobile_viewport
    ? "no_phone_page"
    : !look.https
      ? "no_secure_connection"
      : BOOKS_TIMES.has(category) && !look.booking_hint
        ? "no_booking"
        : null;
  return code && said(FINDINGS[code], look.checked_at);
}
