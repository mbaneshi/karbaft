/** The link in the owner's brief opens the ticket list on those waiting for us. */
import { render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import owner from "../../../../../crates/modules/tickets/src/owner.rs?raw";
import Page from "../e/[type]/+page.svelte";

const at = vi.hoisted(() => ({ url: new URL("http://x/admin/e/ticket") }));
vi.mock("$app/state", () => ({
  page: { params: { type: "ticket" }, url: at.url },
}));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));
vi.mock("$lib/api/modules", () => ({
  modules: async () => [
    {
      enabled: true,
      entities: [
        {
          type: "ticket",
          label: "تیکت",
          label_plural: "تیکت‌ها",
          title_field: "subject",
          schema: {
            type: "object",
            properties: {
              subject: { type: "string" },
              status: {
                type: "string",
                readOnly: true,
                enum: ["open", "resolved"],
                "x-labels": ["منتظر ما", "حل شد"],
              },
            },
          },
        },
      ],
    },
  ],
}));
vi.mock("$lib/api/entities", () => ({
  listEntities: async () => ({
    items: [
      { id: "1", version: 1, data: { subject: "یکم", status: "open" } },
      { id: "2", version: 1, data: { subject: "دوم", status: "resolved" } },
    ],
    next: null,
  }),
}));

// The address as the module writes it, so the two cannot drift apart.
at.url.search = new URL(
  /"(admin\/e\/ticket[^"]*)"/.exec(owner)![1],
  "http://x/",
).search;

describe("the brief's link to tickets", () => {
  it("shows only the tickets waiting for us", async () => {
    render(Page);
    expect(await screen.findByText("یکم")).toBeInTheDocument();
    expect(screen.queryByText("دوم")).toBeNull();
  });
});
