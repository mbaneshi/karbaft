# Language layer slice 3: blog posts in a second language

> Inline execution. Spec: `docs/superpowers/specs/2026-12-17-language-layer-design.md`; ADR 0028. Stacked on slice 2c (local branch `feat/language-layer-2c`), which stacks on merged 2b.

**Goal:** a post can be translated (title and body) and read at `/en/blog/<slug>`; `/en/blog` lists the translated posts; the posts block, the menu link, the sitemap and `hreflang` follow.

## Rulings

- **R1** A post is a translation target `post` (id = the post's id), fields `title` and `body` (Markdown). Same store, same commands, same publish rule (every field filled).
- **R2** The blog index and a posts block on a translated page list only posts that have a published translation, with translated titles. A post with no translation is not listed in that language and `/en/blog/<slug>` for it is 404 (a post is not a page: there is no base-language fallback redirect, because the visitor chose English).
- **R3** Dates: Jalali on Persian pages, plain `YYYY-MM-DD` on Arabic and English pages.
- **R4** `/en/blog` needs the language to be ready, like any language page. Switcher on a post goes to the same post in the other language when it exists, else that language's blog index; `hreflang` and canonical only for posts with two exact alternates.

## Tasks

1. Core: `translatable::post_fields` / `apply_post`; `translation` accepts target `post` (load, fields, validity check). Tests `crates/core/tests/translation.rs`.
2. Server: `language::translated_post(s)`; routes `/{lang}/blog` and `/{lang}/blog/{slug}`; blog, post and posts-block templates in the page language (wording keys, prefix, date); menu link and `has_posts` per language. Tests `language_public.rs`.
3. SEO: sitemap entries and `hreflang` for translated posts and the blog index.
4. Import target `post:<slug>`; dashboard screen lists posts. Docs, ADR paragraph, budget, gate.

## Review focus

A post unpublished after translation; a post whose slug changes; a translated post when the language is off (301 to the Persian post); XSS in a translated body (Markdown sanitised like pages); a post titled with 200 characters.
