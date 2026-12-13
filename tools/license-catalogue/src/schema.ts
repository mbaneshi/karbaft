import { z } from "zod";

const optional = z.string().nullable().optional();

/** One row of the portal's `nlp/nama/search` response, as far as we read it. */
export const PortalRow = z.object({
  Id: z.string(),
  Code: z.string().min(1),
  Title: z.string().min(1),
  Tags: optional,
  isAnnouncement: z.union([z.string(), z.number()]).nullable().optional(),
  FirstOrganizationName: optional,
  FirstOrganizationCode: optional,
  SecondOrganizationName: optional,
  SecondOrganizationCode: optional,
  ThirdOrganizationName: optional,
  ThirdOrganizationCode: optional,
});
export type PortalRow = z.infer<typeof PortalRow>;

export const PortalPage = z.object({
  total: z.number().int().nonnegative(),
  size: z.number().int().positive(),
  page: z.number().int().positive(),
  data: z.array(z.unknown()),
});
export type PortalPage = z.infer<typeof PortalPage>;

export interface Issuer {
  code: string;
  name: string;
}

/** Our catalogue row: titles and issuers only, never personal data. */
export interface License {
  code: string;
  portal_id: string;
  title: string;
  tags: string[];
  issuers: Issuer[];
  announcement: boolean;
}
