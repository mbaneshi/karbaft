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
        pack, report = c.build(SITE, {"/atlas-x.html": "<main>x</main>"})
        self.assertEqual(pack["pages"], [])
        self.assertIn("atlas pages left out 1", report)


if __name__ == "__main__":
    unittest.main()
