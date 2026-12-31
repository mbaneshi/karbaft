# Texts bound to the business profile

Status: proposal for the founder's order after the five clients' sites are out; no code. Author: the `ui` session, with sv's two corrections (one source, opening hours).

## The problem

A business's facts (where it is, how to call, when it is open) are typed as plain text into two or three blocks of the home page (the dentist's home: the name three times, the hours three times) and again somewhere else. Changing the address in one place changes nothing in the others, and nothing tells the owner where the other copies are. The packs fill these copies once, from a vars file, when the site is made.

## Where the facts live today

| Place | What it holds | Read by |
|---|---|---|
| settings `site` | name, tagline, colour, logo, favicon | the header, the title, templates |
| settings `brain` («اطلاعات کسب‌وکار», `core/agent/brain.rs`) | name, industry, services, area, hours (one free sentence), tone, audience, FAQs | the assistant's prompt; nothing on the public page |
| settings `phone` (`server/phone_ui.rs`) | not a profile: the phone-screen options (fold menu, call-and-book bar) with `bar_phone`, a number typed for the bar | the call bar |
| booking `location` record + availability rules | address, time zone; the opening hours a program can read (`server/opening.rs`, v0.18.27: the `open=` line becomes booking rules and the sentence on the page) | booking, the hours sentence |
| blocks of the home page (`contact`, `hours`, `facts`, paragraphs) | typed copies of address, phone, mobile, hours | the public page |

`brain.name` and `site.name` are already two names for one thing.

## Decision 1: one source

**`brain` becomes the business profile; it is the one source.** It is already the group called «اطلاعات کسب‌وکار», already audited as public data, already in every site, and the assistant already reads it. It gains nine optional fields: `city`, `address`, `phone` (a landline with its code), `mobile`, `map_link`, `instagram`, `bale`, `council_line` and keeps `hours` (below). No fourth group. `site.name` and `site.tagline` stay where they are (the public identity, rendered by the header); `brain.name` reads `site.name` (read-only in the form) so there is one name.

What the others read from it:

- the `contact`, `hours` and `facts` blocks, the footer and the structured data (SEO) take their value from the profile when their own field is empty, and a pack's text carries a placeholder `{{profile.address|sample wording}}` (same syntax as the vars, resolved at render time; the part after `|` is the fallback while the profile is empty, so the sample marks and the delivery list keep working);
- the call bar's `phone.bar_phone` defaults to `profile.phone` (a number typed there still wins: it is the owner's choice for the bar);
- the booking `location` named `main` takes `address` and `phone` from the profile when its own are empty (a business with several places keeps typing the others on their locations);
- the assistant's compact profile text adds these fields.

Applying a pack writes the vars-file values into the **profile**, not into the page texts; the texts keep their placeholders, so a new site is bound from its first day.

## Decision 2: hours

`{{profile.hours}}` is resolved in this order: (1) the opening hours a program can read, where the site has them (the availability rules of `main`, turned into the sentence by `opening.rs`); (2) the typed sentence `brain.hours`; (3) the fallback of the placeholder. When rules exist, the profile form shows the sentence read-only with a link to the booking hours, and `brain.hours` stays visible (the assistant still reads it) with one line when the two differ («ساعت نوبت‌گیری با این جمله یکی نیست»); the bound text always follows the rules. A site without booking (the leads packs) types one sentence, as today.

## Sites that live today

Nothing is rewritten and nothing changes at upgrade: the new fields are optional with defaults (`brain` keeps its audited, additive shape; one frozen schema entry and one golden change). A typed text stays typed for ever. Where the profile is empty and a copy exists (a `contact` block's address, the `main` location's address, the sentence in `brain.hours`), the settings page offers «از صفحه برداشته شود؟» with the found value; when two copies differ it lists them side by side and the owner picks one. In a block, when a typed text equals a profile value exactly, the editor offers «وصل شود؟»; when they differ it says nothing. Never automatic.

## What the editor shows

In a text field a button «درج از مشخصات» inserts a chip («نشانی»). The chip shows the current value and links to the profile. On a phone it is the same field with one more button. An empty profile value with no fallback hides a `facts` item and an empty paragraph; the council rule (no number without a number) holds by construction because the whole council sentence is the setting.

## Order and size

(a) the profile fields, their golden and the render-time resolver in text props (small, kernel); (b) pack apply writes profile values and keeps placeholders (the vars test changes); (c) the readers: footer, contact and hours blocks, structured data, call bar default, `main` location default; (d) the editor chip and the two offers (dashboard); (e) the assistant is taught the placeholder. Each is its own PR; (a) and (d) can ship first.

## Risks

The sample-text check and the delivery list must treat a placeholder with a sample fallback as sample text (the marks are in the fallback, so they already do). Per-language values: the profile fields are translatable like the other settings. The audit list of `brain` gains the new keys (public data only; the phone and address of a business are public by purpose, never a person's). Two readers that disagree (rules and sentence) are visible, not hidden.

## Not decided here

Binding anything beyond the nine keys; a profile per location; an automatic migration (rejected: a client's own words are not ours to rewrite).
