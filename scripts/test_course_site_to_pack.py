import unittest

import course_site_to_pack as c

SITE = c.Site("https://farzanica.ir")

CHAPTER = """<html><head><title>مقدمه | درس — فرزانیکا</title>
<meta name="description" content="Dive"><link rel="canonical" href="https://farzanica.ir/library/c/dl/004.html"></head>
<body><main class="wrap read"><p class="crumbs">x</p>
<aside class="notice"><strong>ترجمهٔ ماشینی</strong><span>اثر اصلی</span></aside>
<details class="toc"><summary>فهرست</summary><ul><li>skip me</li></ul></details>
<article class="doc"><h1 id="sec-a">مقدمه</h1>
<h2 id="یک-مثال">یک مثال</h2>
<p>در <math display="inline" xmlns="http://www.w3.org/1998/Math/MathML"><semantics><mrow><mn>100</mn></mrow><annotation encoding="application/x-tex">100</annotation></semantics></math> موارد <em>مهم</em>
 و <a href="#یک-مثال">این</a> و <a href="#tbl-gone">آن</a> و <a href="005.html">بعدی</a> و <a href="https://d2l.ai/x">بیرون</a>.</p>
<p><math display="block"><mi>x</mi></math></p>
<pre class="text"><code>a  b
c</code></pre>
<p class="figomit">figure omitted</p>
<table><caption>عنوان</caption><thead><tr><th>الف</th><th>ب</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>
<script>evil()</script>
</article><nav class="pager"><a href="003.html">→ قبلی</a><a href="index.html">فهرست</a><a href="005.html">بعدی ←</a></nav></main></body></html>"""


class Convert(unittest.TestCase):
    def test_chapter_becomes_a_page_with_toc_math_code_and_pager(self):
        page, head, info = c.chapter_page(SITE, "/library/c/dl/004.html", CHAPTER)
        md = "\n\n".join(b["props"]["markdown"] for b in page["doc"]["sections"][0]["blocks"])
        self.assertEqual(page["slug"], "dl-004")
        self.assertEqual(page["title"], "مقدمه")
        self.assertTrue(md.index("# مقدمه") < md.index("[TOC]"), "the h1 comes first")
        self.assertIn("[TOC]", md)
        self.assertNotIn("skip me", md)
        self.assertIn("> [!NOTE]", md)
        self.assertIn("`mathml:<math", md)  # inline formula as a code span
        self.assertIn("```mathml\n<math display=\"block\">", md)  # display formula as a fence
        self.assertIn("```\na  b\nc\n```", md)  # code keeps its spaces
        self.assertIn("| الف | ب |", md)
        self.assertNotIn("figure omitted", md)
        self.assertNotIn("evil", md)
        self.assertIn("## یک مثال", md)
        self.assertEqual(info["formulas"], 2)
        self.assertNotIn("annotation", md)
        self.assertNotIn("semantics", md)
        self.assertEqual(head["canonical"], "https://farzanica.ir/library/c/dl/004.html")

    def test_links(self):
        page, _, info = c.chapter_page(SITE, "/library/c/dl/004.html", CHAPTER)
        md = "\n\n".join(b["props"]["markdown"] for b in page["doc"]["sections"][0]["blocks"])
        self.assertIn("[این](#یک-مثال)", md)  # a heading that exists here
        self.assertNotIn("(#tbl-gone)", md)  # an anchor that does not: text only
        self.assertIn("آن", md)
        self.assertEqual(info["dropped_links"], 1)
        self.assertIn("[بعدی](/library/c/dl/005.html)", md)  # relative -> site path
        self.assertIn("[بیرون](https://d2l.ai/x)", md)
        self.assertIn("[→ قبلی](/library/c/dl/003.html)", md)  # the pager

    def test_build_makes_aliases_and_seo_for_every_page_and_is_deterministic(self):
        pages = {"/library/c/dl/004.html": CHAPTER, "/library/c/dl/index.html": "<main><h1>درس</h1><ul><li><a href='004.html'>مقدمه</a></li></ul></main>"}
        pack1, report = c.build(SITE, pages)
        pack2, _ = c.build(SITE, dict(reversed(list(pages.items()))))
        self.assertEqual(pack1, pack2)
        aliases = {r["data"]["path"]: r["data"]["target"] for r in pack1["seed"] if r["type"] == "alias"}
        self.assertEqual(aliases["/library/c/dl/004.html"], "dl-004")
        self.assertEqual(aliases["/library/c/dl/index.html"], "dl-index")
        seo = [r for r in pack1["seed"] if r["type"] == "seo_meta"]
        self.assertEqual(len(seo), 2)
        self.assertEqual(len({r["key"] for r in pack1["seed"]}), len(pack1["seed"]))
        self.assertIn("pages 2", report)

    def test_alias_paths_are_in_the_stored_form(self):
        self.assertEqual(c.normal("/Library/C/%D8%AF/001.HTML"), "/library/c/د/001.html")
        self.assertEqual(c.normal("/a/b/"), "/a/b")

    def test_slugs_match_the_renderer_rule(self):
        self.assertEqual(c.slug_of("مؤلفه‌های کلیدی"), "مؤلفههای-کلیدی")
        self.assertEqual(c.slug_of("Setup & Use"), "setup-use")

    def test_resource_and_knowledge_pages_are_imported_with_ascii_slugs(self):
        pages = {
            "/library/r/2201.09873.html": "<main><h1>مقاله</h1><p>متن</p></main>",
            "/library/k/CMOS-transistor.html": "<main><h1>ترانزیستور</h1><p>متن</p></main>",
        }
        pack, _ = c.build(SITE, pages)
        self.assertEqual({p["slug"] for p in pack["pages"]}, {"r-2201-09873", "k-cmos-transistor"})
        aliases = {r["data"]["path"] for r in pack["seed"] if r["type"] == "alias"}
        self.assertEqual(aliases, {"/library/r/2201.09873.html", "/library/k/cmos-transistor.html"})
        md = pack["pages"][0]["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertTrue(md.startswith("# "), md)

    def test_a_very_long_body_is_split_at_paragraphs_never_inside_a_fence(self):
        para = "كلمه " * 200
        md = "\n\n".join([para] * 50 + ["```\ncode\n\nmore code\n```"] + [para] * 50)
        chunks = c.split_markdown(md, limit=20_000)
        self.assertGreater(len(chunks), 3)
        self.assertEqual("\n\n".join(chunks), md)  # nothing lost, nothing added
        for ch in chunks:
            self.assertEqual(ch.count("```") % 2, 0, "a fence is never cut")
        self.assertEqual(c.split_markdown("short"), ["short"])

    def test_atlas_pages_are_reported_not_imported(self):
        pack, report = c.build(SITE, {"/atlas-x.html": "<main>x</main>", "/atlas.html": "<main>x</main>"})
        self.assertEqual(pack["pages"], [])
        self.assertIn("atlas pages left out 2", report)

    def test_top_level_pages_are_imported_with_an_alias_at_the_html_address(self):
        pages = {
            "/concept-bridge-uncertainty.html": "<main><h1>عدم قطعیت</h1><p>متن</p></main>",
            "/disciplines.html": "<main><h1>رشته‌ها</h1><p>متن</p></main>",
            "/About.html": "<main><h1>درباره</h1><p>متن</p></main>",
        }
        pack, report = c.build(SITE, pages)
        self.assertEqual({p["slug"] for p in pack["pages"]}, {"concept-bridge-uncertainty", "disciplines", "about"})
        aliases = {r["data"]["path"]: r["data"]["target"] for r in pack["seed"] if r["type"] == "alias"}
        self.assertEqual(aliases["/concept-bridge-uncertainty.html"], "concept-bridge-uncertainty")
        self.assertEqual(aliases["/about.html"], "about")
        self.assertIn("site pages: 3 pages", report)

    def test_pages_in_another_language_are_reported_not_imported(self):
        pack, report = c.build(SITE, {"/en/about.html": "<main>x</main>", "/en/": "<main>x</main>"})
        self.assertEqual(pack["pages"], [])
        self.assertIn("pages in another language left out 2", report)

    def test_a_course_index_also_answers_at_its_folder_address(self):
        pack, _ = c.build(SITE, {"/library/c/dl/index.html": "<main><h1>درس</h1></main>"})
        aliases = {r["data"]["path"]: r["data"]["target"] for r in pack["seed"] if r["type"] == "alias"}
        self.assertEqual(aliases["/library/c/dl"], "dl-index")
        self.assertEqual(aliases["/library/c/dl/index.html"], "dl-index")
        self.assertEqual(len({r["key"] for r in pack["seed"]}), len(pack["seed"]))

    def test_links_to_pages_outside_the_pack_keep_pointing_at_the_original(self):
        pages = {
            "/a.html": "<main><h1>الف</h1><p><a href='b.html'>ب</a> <a href='atlas-x.html'>اطلس</a> "
                       "<a href='/en/a.html'>English</a> <a href='gone.html#part'>نیست</a> "
                       "<a href='/library/c/dl/'>درس</a> <a href='./'>خانه</a> <a href='https://doi.org/1'>منبع</a></p></main>",
            "/b.html": "<main><h1>ب</h1></main>",
            "/": "<main><h1>خانه</h1></main>",
            "/library/c/dl/index.html": "<main><h1>درس</h1></main>",
        }
        pack, report = c.build(SITE, pages)
        md = next(p for p in pack["pages"] if p["slug"] == "a")["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("[ب](/b.html)", md)  # in the pack: stays on this site
        self.assertIn("[درس](/library/c/dl/)", md)  # the folder form of a course index
        self.assertIn("[خانه](/)", md)
        self.assertIn("[اطلس](https://farzanica.ir/atlas-x.html)", md)  # left out: the original answers
        self.assertIn("[English](https://farzanica.ir/en/a.html)", md)
        self.assertIn("[نیست](https://farzanica.ir/gone.html#part)", md)
        self.assertIn("[منبع](https://doi.org/1)", md)
        self.assertIn("links left pointing at the original 3", report)

    def test_form_controls_and_hidden_parts_are_left_out(self):
        h = ("<main><h1>منابع</h1><section class='controls'><label>جستجو <input type='search'></label>"
             "<button>پاک‌کردن</button><select><option>همه</option></select></section>"
             "<p hidden>پنهان</p><details><summary>راهنما</summary><p>توضیح</p></details><p>متن اصلی</p></main>")
        page, _, _ = c.simple_page(SITE, "/sources.html", "sources", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        for gone in ("جستجو", "پاک‌کردن", "همه", "پنهان"):
            self.assertNotIn(gone, md)
        self.assertIn("**راهنما**", md)
        self.assertIn("توضیح", md)
        self.assertIn("متن اصلی", md)

    def test_text_is_escaped_so_markdown_does_not_read_it_as_syntax(self):
        h = ("<main><h1>عنوان</h1><p>توکن &lt;unk&gt; و ![](x.jpg) و A*STAR و tom_wujec و $$a\\\\ b$$ و &amp;lt; و [12]</p>"
             "<p><code>x_y*z</code></p><pre>a_b &lt;c&gt;</pre></main>")
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        for kept in ("\\<unk\\>", "!\\[\\](x.jpg)", "A\\*STAR", "tom\\_wujec", "$$a\\\\\\\\ b$$", "\\&lt;", "\\[12\\]"):
            self.assertIn(kept, md)
        self.assertIn("`x_y*z`", md)  # code is left as it is
        self.assertIn("```\na_b <c>\n```", md)

    def test_emphasis_never_starts_or_ends_with_a_space(self):
        h = ("<main><h1>عنوان</h1><p class='caution'><strong>نکتهٔ احتیاط: </strong><span>متن</span> و<em> کج </em>پایان"
             " <strong></strong><b> </b>.</p></main>")
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("**نکتهٔ احتیاط:** متن و *کج* پایان", md)
        self.assertNotIn("****", md)

    def test_a_formula_inside_emphasis_loses_the_emphasis_not_the_formula(self):
        h = '<main><h1>عنوان</h1><p>(<strong><math display="block"><mi>x</mi></math></strong>) و <b>متن</b></p></main>'
        page, _, info = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn('```mathml\n<math display="block"><mi>x</mi></math>\n```', md)
        self.assertEqual(md.count("**"), 2)  # only around the plain text
        self.assertIn("**متن**", md)
        self.assertEqual(info["formulas"], 1)

    def test_a_summary_holding_a_heading_is_not_made_bold_and_leaves_no_empty_bullet(self):
        h = ("<main><h1>رشته‌ها</h1><ul class='tree'><li><details><summary><h3>ریاضیات</h3><span class='sub'>۵ زیرشاخه</span></summary>"
             "<p>مطالعهٔ عدد</p></details></li></ul></main>")
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("### ریاضیات ۵ زیرشاخه", md)
        self.assertNotIn("**", md)
        self.assertNotRegex(md, r"(?m)^\s*-\s*$")  # no bullet with nothing after it
        self.assertIn("مطالعهٔ عدد", md)

    def test_a_list_item_that_starts_with_a_paragraph_keeps_its_bullet(self):
        h = "<main><h1>منابع</h1><ul><li><p>یک</p></li><li><p>دو</p><p>ادامه</p></li></ul><ol><li><div>سه</div></li></ol></main>"
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("- یک\n- دو", md)
        self.assertIn("1. سه", md)
        self.assertIn("ادامه", md)

    def test_emphasis_around_a_symbol_alone_is_dropped(self):
        h = "<main><h1>عنوان</h1><p>رادیکال (<strong><sup>•</sup></strong>OH) و <em>متن</em></p></main>"
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("(•OH)", md)
        self.assertNotIn("**", md)
        self.assertIn("*متن*", md)

    def test_emphasis_inside_the_same_emphasis_is_written_once(self):
        h = "<main><h1>عنوان</h1><p>الگوی <em>I<em>r</em></em>(<em>x</em>) و <strong>الف <b>ب</b> ج</strong></p></main>"
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("*Ir*(*x*)", md)
        self.assertIn("**الف ب ج**", md)

    def test_emphasis_right_after_the_same_emphasis_is_one_run(self):
        h = "<main><h1>عنوان</h1><p>مرجع <em>I</em><sub><em>r</em></sub>(<em>x</em>, <em>y</em>)</p></main>"
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("مرجع *Ir*(*x*, *y*)", md)

    def test_a_list_of_cards_becomes_headings_not_stray_bullets(self):
        h = ("<main><h1>نقشه</h1><ul class='cards'><li><h3><a href='place-x.html'>فیزیک</a></h3><p>پرسش</p>"
             "<p class='meta'>۴ کشف</p></li><li><h3>شیمی</h3><p>پرسش دوم</p></li><li></li></ul></main>")
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("### [فیزیک](/place-x.html)", md)
        self.assertIn("### شیمی", md)
        # a line holding only "-" under a text line would turn that line into a heading
        self.assertNotRegex(md, r"(?m)^\s*-\s*$")

    def test_a_definition_list_reads_as_term_and_value_lines(self):
        h = "<main><h1>نهاد</h1><dl><dt>دفترِ مرکزی</dt><dd>هایدلبرگ، آلمان</dd><dt>سالِ تأسیس</dt><dd>۱۹۷۴</dd></dl></main>"
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("**دفترِ مرکزی**: هایدلبرگ، آلمان\n\n**سالِ تأسیس**: ۱۹۷۴", md)

    def test_an_anchor_to_a_heading_of_the_same_page_is_kept(self):
        h = "<main><h1>صفحه</h1><p><a href='#بخش-دو'>پرش</a> <a href='#nowhere'>هیچ</a></p><h2>بخش دو</h2></main>"
        page, _, info = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertIn("[پرش](#بخش-دو)", md)
        self.assertNotIn("(#nowhere)", md)
        self.assertEqual(info["dropped_links"], 1)

    def test_a_headline_kept_in_the_page_header_comes_first(self):
        h = ('<body><header class="top"><nav class="nav"><a class="brand" href="./">فرزانیکا</a><a href="about.html">درباره</a></nav>'
             '<div class="tools"><button>English</button></div>'
             '<div class="hero"><p class="eyebrow">پل · <a href="place-x.html">فیزیک</a></p><h1>عدم قطعیت</h1><p class="deck">سه معنا</p></div></header>'
             '<main><p>متن اصلی</p></main></body>')
        page, _, _ = c.simple_page(SITE, "/concept-x.html", "concept-x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertEqual(page["title"], "عدم قطعیت")
        self.assertLess(md.index("# عدم قطعیت"), md.index("متن اصلی"))
        self.assertLess(md.index("پل"), md.index("# عدم قطعیت"))
        self.assertIn("سه معنا", md)
        self.assertIn("[فیزیک](/place-x.html)", md)
        for gone in ("English", "درباره", "فرزانیکا"):
            self.assertNotIn(gone, md)  # the menu and the controls are not page content

    def test_a_page_with_its_headline_in_main_ignores_the_page_header(self):
        h = '<body><header><h1>سربرگ سایت</h1></header><main><h1>صفحه</h1><p>متن</p></main></body>'
        page, _, _ = c.simple_page(SITE, "/x.html", "x", h)
        md = page["doc"]["sections"][0]["blocks"][0]["props"]["markdown"]
        self.assertEqual(page["title"], "صفحه")
        self.assertNotIn("سربرگ سایت", md)

    def test_the_site_name_menu_and_footer_note_come_from_the_home_page(self):
        home = ('<body><header><nav aria-label="site"><a class="brand" href="./">فرزانیکا</a>'
                '<a href="./" aria-current="page">نقشه</a><a href="disciplines.html">رشته‌ها</a>'
                '<a href="atlas.html">اطلس</a><a href="https://example.org/">بیرون</a></nav><h1>خانه</h1></header>'
                '<main><p>متن</p></main>'
                '<footer><p>پیش‌نویسِ عمومی.</p><p>مجوز <bdi>CC BY 4.0</bdi></p><p><a href="about.html">دربارهٔ این سایت</a></p></footer></body>')
        pack, _ = c.build(SITE, {"/": home, "/disciplines.html": "<main><h1>رشته‌ها</h1></main>",
                                 "/about.html": "<main><h1>درباره</h1></main>"})
        self.assertEqual(pack["site"]["name"], "فرزانیکا")
        self.assertEqual(pack["chrome"]["menu"], [
            {"label": "نقشه", "href": "/"},
            {"label": "رشته‌ها", "href": "/disciplines.html"},
            {"label": "اطلس", "href": "https://farzanica.ir/atlas.html"},  # left out of the pack
            {"label": "بیرون", "href": "https://example.org/"},
        ])
        self.assertEqual(pack["chrome"]["footer_note"], "پیش‌نویسِ عمومی. مجوز CC BY 4.0")
        self.assertEqual(pack["chrome"]["footer_links"], [{"label": "دربارهٔ این سایت", "href": "/about.html"}])

    def test_a_site_without_a_home_page_menu_gets_no_site_settings(self):
        pack, _ = c.build(SITE, {"/library/c/dl/index.html": "<main><h1>درس</h1></main>"})
        self.assertNotIn("site", pack)
        self.assertNotIn("chrome", pack)

    def test_head_reads_tags_that_carry_other_attributes_and_the_json_ld(self):
        h = ('<html><head><title data-fa="الف" data-en="A">عنوان — فرزانیکا</title>'
             '<meta name="description" data-fa="x" data-en="y" content="توضیح &amp; بیشتر">'
             '<link rel="canonical" href="https://farzanica.ir/c.html">'
             '<script type="application/ld+json">{"@context": "https://schema.org",\n "@type": "Article", "headline": "عنوان"}</script>'
             '</head><body><main><h1>عنوان</h1></main></body></html>')
        head = c.head_of(h)
        self.assertEqual(head["title"], "عنوان — فرزانیکا")
        self.assertEqual(head["description"], "توضیح & بیشتر")
        self.assertEqual(head["canonical"], "https://farzanica.ir/c.html")
        self.assertEqual(head["jsonld"], '{"@context":"https://schema.org","@type":"Article","headline":"عنوان"}')
        pack, _ = c.build(SITE, {"/c.html": h})
        seo = next(r for r in pack["seed"] if r["type"] == "seo_meta")["data"]
        self.assertEqual(seo["jsonld"], head["jsonld"])
        self.assertEqual(seo["title"], "عنوان — فرزانیکا")

    def test_json_ld_that_is_broken_or_too_long_is_left_out(self):
        self.assertEqual(c.head_of('<script type="application/ld+json">{oops</script>')["jsonld"], "")
        long = '<script type="application/ld+json">{"a": "%s"}</script>' % ("x" * 21000)
        self.assertEqual(c.head_of(long)["jsonld"], "")
        two = ('<script type="application/ld+json">{"a": 1}</script>'
               '<script type="application/ld+json">{"b": 2}</script>')
        self.assertEqual(c.head_of(two)["jsonld"], '[{"a":1},{"b":2}]')


def plain_page(h1, body, extra=""):
    return ('<html><head><title>t</title></head><body><nav><a class="brand" href="./">%s</a>'
            '<a href="about.html">%s</a></nav><main><h1>%s</h1>%s</main>'
            '<footer><p>%s</p></footer></body></html>') % (extra or "فرزانیکا", "درباره", h1, body, "یادداشت")


class English(unittest.TestCase):
    PAGES = {
        "/": plain_page("خانه", '<p><a href="about.html">درباره</a></p>'),
        "/about.html": plain_page("درباره", "<p>متن</p>"),
        "/en/": plain_page("Map", '<p><a href="about.html">About</a> <a href="library/c/a/001.html">lesson</a></p>', "Farzanica")
            .replace(">درباره</a></nav>", ">About</a></nav>").replace("<p>یادداشت</p>", "<p>Note</p>"),
        "/en/about.html": plain_page("About", "<p>Words</p>"),
        "/library/c/a/001.html": CHAPTER,
    }

    def rows(self, pages=None):
        pack, report = c.build(c.Site("https://farzanica.ir"), pages or self.PAGES, english=True)
        return pack, {r["target"]: r for r in pack["translations"]}, report

    def test_english_copies_become_published_translations_of_their_pages(self):
        pack, rows, report = self.rows()
        self.assertEqual(pack["languages"], {"base": "fa", "enabled": ["en"]})
        about = rows["page:about"]
        self.assertEqual((about["lang"], about["published"]), ("en", True))
        self.assertEqual(about["fields"]["title"], "About")
        self.assertIn("Words", about["fields"]["block:body-1/markdown"])
        self.assertIn("English pages 2", report)

    def test_english_links_name_the_page_so_the_language_prefix_can_be_added(self):
        _, rows, _ = self.rows()
        md = rows["page:home"]["fields"]["block:body-1/markdown"]
        self.assertIn("[About](/about)", md)
        self.assertIn("[lesson](/a-001)", md)

    def test_the_name_menu_and_footer_are_translated_by_their_persian_links(self):
        _, rows, _ = self.rows()
        self.assertEqual(rows["settings:site"]["fields"]["name"], "Farzanica")
        chrome = rows["settings:chrome"]["fields"]
        self.assertEqual(chrome["menu:/about.html/label"], "About")
        self.assertEqual(chrome["footer_note"], "Note")

    def test_an_english_copy_that_splits_differently_is_cut_to_match(self):
        for n, count in ((2, 1), (1, 3), (3, 2)):
            blocks = c.text_blocks("\n\n".join(f"p{i}" for i in range(6)))
            blocks = [{"props": {"markdown": "\n\n".join(f"p{i}-{j}" for j in range(6))}} for i in range(count)]
            parts = c.fit_parts([b["props"]["markdown"] for b in blocks], n)
            self.assertEqual(len(parts), n)
            self.assertEqual("\n\n".join(parts), "\n\n".join(b["props"]["markdown"] for b in blocks))
        self.assertIsNone(c.fit_parts(["one paragraph"], 2))

    def test_old_english_addresses_are_redirected_to_the_new_ones(self):
        pack, _, _ = self.rows()
        self.assertIn("redirects", pack["modules"])
        rules = {r["data"]["from"]: r["data"]["to"] for r in pack["seed"] if r["type"] == "redirects_rule"}
        self.assertEqual(rules, {"/en/about.html": "/en/about", "/en/index.html": "/en"})

    def test_no_english_copy_at_all_is_still_reported(self):
        persian = {p: h for p, h in self.PAGES.items() if not p.startswith("/en/")}
        _, _, report = self.rows(persian)
        self.assertIn("English pages 0, left out because the two copies split differently 0", report)

    def test_menu_labels_without_an_english_one_are_reported(self):
        _, _, report = self.rows()
        self.assertIn("menu labels left in Persian: 0", report)
        longer = self.PAGES["/en/"].replace(">About</a></nav>", '>About</a><a href="x.html">More</a></nav>')
        _, rows, report = self.rows({**self.PAGES, "/en/": longer})
        self.assertNotIn("menu:/about.html/label", rows["settings:chrome"]["fields"])
        self.assertIn("menu labels left in Persian: 1", report)

    def test_without_english_the_pack_is_as_before(self):
        pack, _ = c.build(c.Site("https://farzanica.ir"), self.PAGES)
        self.assertNotIn("translations", pack)
        self.assertNotIn("languages", pack)


if __name__ == "__main__":
    unittest.main()
