import json
import os
import sqlite3
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "export-licenses.py")

TYPES = """CREATE TABLE license_types (
  id TEXT PRIMARY KEY, uid TEXT, code TEXT, title_fa TEXT NOT NULL, official_title_fa TEXT,
  org1_name TEXT, introduction_fa TEXT, guide_message_fa TEXT, receive_method TEXT, receiver_types TEXT,
  issue_duration TEXT, issue_duration_unit TEXT, validity TEXT, validity_unit TEXT,
  source_url TEXT NOT NULL, catalog_retrieved_at TEXT NOT NULL, detail_retrieved_at TEXT, tags TEXT)"""
FACTS = """CREATE TABLE license_facts (license_id TEXT PRIMARY KEY, sector TEXT NOT NULL,
  family_id TEXT, for_person INTEGER NOT NULL DEFAULT 0, for_company INTEGER NOT NULL DEFAULT 0,
  for_foreign INTEGER NOT NULL DEFAULT 0)"""
CHECKS = "CREATE TABLE license_checks (id TEXT PRIMARY KEY, label_fa TEXT NOT NULL, is_base_kit INTEGER NOT NULL)"
AUTHORITIES = "CREATE TABLE license_authorities (id TEXT PRIMARY KEY, name_fa TEXT NOT NULL)"
ITEMS = """CREATE TABLE license_items (
  license_id TEXT NOT NULL, kind TEXT NOT NULL, seq INTEGER NOT NULL, label_fa TEXT NOT NULL,
  description_fa TEXT, answer_reference TEXT, gateway TEXT, mode TEXT, amount TEXT,
  PRIMARY KEY (license_id, kind, seq))"""


def build(path):
    db = sqlite3.connect(path)
    for ddl in (TYPES, FACTS, ITEMS, CHECKS, AUTHORITIES):
        db.execute(ddl)
    rows = [
        ("1", "c1", "الف", "رسمی الف", "اتحادیه", "7", "روز کاری", "5", "سال",
         "2026-11-25T10:00:00Z", "2026-11-26T10:00:00Z"),
        ("2", None, "ب", None, None, None, None, None, None, "2026-11-25T10:00:00Z", None),
        ("3", "c3", "ج", None, "سازمان", "3", None, None, None, "2026-11-25T10:00:00Z", None),
    ]
    for r in rows:
        db.execute(
            "INSERT INTO license_types (id, code, title_fa, official_title_fa, org1_name,"
            " issue_duration, issue_duration_unit, validity, validity_unit, source_url,"
            " catalog_retrieved_at, detail_retrieved_at)"
            " VALUES (?,?,?,?,?,?,?,?,?,'https://x.test/'||?,?,?)",
            (*r[:9], r[0], r[9], r[10]),
        )
        families = {"1": ("f1", 1, 0, 0), "2": ("f1", 0, 1, 0), "3": (None, 0, 0, 1)}
        db.execute("INSERT INTO license_facts VALUES (?, ?, ?, ?, ?, ?)", (r[0], "صنفی", *families[r[0]]))
        db.execute("UPDATE license_types SET receiver_types = ? WHERE id = ?",
                   ("اشخاص حقیقی" if r[0] == "1" else None, r[0]))
        db.execute("UPDATE license_types SET tags = ? WHERE id = ?",
                   ({"1": "غذا، پذیرایی", "2": "  "}.get(r[0]), r[0]))
    db.executemany(
        "INSERT INTO license_items VALUES (?,?,?,?,?,?,?,?,?)",
        [
            ("1", "document", 1, "مدرک", None, None, None, None, None),
            ("1", "condition", 2, "شرط دوم", "توضیح", None, None, None, None),
            ("1", "condition", 1, "شرط اول", None, None, None, None, None),
            ("1", "cost", 1, "هزینه", None, None, None, None, "۱۰۰"),
            ("1", "inquiry", 1, "استعلام", None, "وزارت الف / سازمان ب", "درگاه ملی", "برخط", None),
            ("1", "inquiry", 2, "استعلام دوم", None, "  ", "", "غیر برخط", None),
        ],
    )
    db.executemany("INSERT INTO license_checks VALUES (?,?,?)",
                   [("c1", "استعلام", 1), ("c2", "استعلام دوم", 0)])
    db.executemany("INSERT INTO license_authorities VALUES (?,?)",
                   [("a1", "وزارت الف / سازمان ب")])
    db.commit()
    db.close()


class Export(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.src = os.path.join(self.dir.name, "src.sqlite")
        self.out = os.path.join(self.dir.name, "out.jsonl")
        build(self.src)

    def tearDown(self):
        self.dir.cleanup()

    def run_export(self, *extra):
        subprocess.run([sys.executable, SCRIPT, self.src, self.out, *extra], check=True)
        with open(self.out, encoding="utf-8") as f:
            return [json.loads(line) for line in f]

    def test_batches_and_fields(self):
        lines = self.run_export("--batch", "2")
        self.assertEqual([len(b["licenses"]) for b in lines], [2, 1])
        first = lines[0]["licenses"][0]
        self.assertEqual(first["id"], "1")
        self.assertEqual(first["title"], "الف")
        self.assertEqual(first["official_title"], "رسمی الف")
        self.assertEqual(first["issuer"], "اتحادیه")
        self.assertEqual(first["sector"], "صنفی")
        self.assertEqual(first["issue_duration"], "7 روز کاری")
        self.assertEqual(first["validity"], "5 سال")
        self.assertEqual(first["retrieved_at"], "2026-11-26T10:00:00Z")
        self.assertEqual(first["source_url"], "https://x.test/1")
        self.assertEqual(
            [(i["kind"], i["seq"]) for i in first["items"]],
            [("condition", 1), ("condition", 2), ("cost", 1), ("document", 1), ("inquiry", 1), ("inquiry", 2)],
        )
        self.assertEqual(first["items"][2]["amount"], "۱۰۰")

    def test_nulls_stay_null(self):
        lines = self.run_export("--batch", "2")
        second = lines[0]["licenses"][1]
        for key in ("code", "official_title", "issuer", "issue_duration", "validity"):
            self.assertIsNone(second[key], key)
        self.assertEqual(second["items"], [])
        self.assertEqual(second["retrieved_at"], "2026-11-25T10:00:00Z")
        third = lines[1]["licenses"][0]
        self.assertEqual(third["issue_duration"], "3")

    def item(self, kind, seq):
        first = self.run_export()[0]["licenses"][0]
        return next(i for i in first["items"] if (i["kind"], i["seq"]) == (kind, seq))

    def test_new_item_fields_are_exported(self):
        i = self.item("inquiry", 1)
        self.assertEqual(i["answered_by"], "وزارت الف / سازمان ب")
        self.assertEqual(i["gateway"], "درگاه ملی")
        self.assertEqual(i["mode"], "برخط")
        self.assertEqual(self.item("inquiry", 2)["mode"], "غیر برخط")

    def test_blank_new_fields_are_null(self):
        i = self.item("inquiry", 2)
        self.assertIsNone(i["answered_by"])
        self.assertIsNone(i["gateway"])
        d = self.item("document", 1)
        self.assertEqual((d["answered_by"], d["gateway"], d["mode"]), (None, None, None))

    def test_receiver_types_are_exported(self):
        lines = self.run_export("--batch", "2")
        self.assertEqual(lines[0]["licenses"][0]["receiver_types"], "اشخاص حقیقی")
        self.assertIsNone(lines[0]["licenses"][1]["receiver_types"])

    def test_old_fields_are_unchanged(self):
        i = self.item("cost", 1)
        self.assertEqual(
            {k: i[k] for k in ("kind", "seq", "label", "description", "amount")},
            {"kind": "cost", "seq": 1, "label": "هزینه", "description": None, "amount": "۱۰۰"},
        )

    def test_oracle_lists_families_base_kit_authorities_and_flags(self):
        oracle_path = os.path.join(self.dir.name, "oracle.json")
        self.run_export("--oracle", oracle_path)
        with open(oracle_path, encoding="utf-8") as f:
            oracle = json.load(f)
        self.assertEqual(oracle["families"], [["1", "2"]])
        self.assertEqual(oracle["base_kit"], ["استعلام"])
        self.assertEqual(oracle["authorities"], ["وزارت الف / سازمان ب"])
        self.assertEqual(oracle["applicant"], {"1": [1, 0, 0], "2": [0, 1, 0], "3": [0, 0, 1]})

    def test_only_the_last_line_asks_for_derive(self):
        lines = self.run_export("--batch", "1")
        self.assertEqual(len(lines), 3)
        self.assertEqual([("derive" in l) for l in lines], [False, False, True])
        self.assertIs(lines[-1]["derive"], True)

    def test_no_derive_leaves_the_flag_out(self):
        lines = self.run_export("--batch", "1", "--no-derive")
        self.assertTrue(all("derive" not in l for l in lines))

    def test_tags_are_exported_and_a_blank_one_is_null(self):
        lics = [l for line in self.run_export() for l in line["licenses"]]
        self.assertEqual([l["tags"] for l in lics], ["غذا، پذیرایی", None, None])

    def test_sector_names_go_on_the_last_line_only(self):
        taxonomy = os.path.join(self.dir.name, "sectors.ts")
        with open(taxonomy, "w", encoding="utf-8") as f:
            f.write('export const SECTORS = [\n  {\n    slug: "food",\n    name_fa: "غذا و خوراکی",\n'
                    '    keywords: ["غذا"],\n  },\n  { slug: "retail", name_fa: "فروشگاه و بازرگانی", keywords: [] },\n];\n')
        lines = self.run_export("--batch", "2", "--sectors", taxonomy)
        self.assertNotIn("sectors", lines[0])
        self.assertEqual(lines[-1]["sectors"], [
            {"slug": "food", "name": "غذا و خوراکی"},
            {"slug": "retail", "name": "فروشگاه و بازرگانی"},
            {"slug": "other", "name": "سایر"},
        ])
        self.assertNotIn("sectors", self.run_export()[-1])

    def test_source_is_opened_read_only(self):
        before = os.path.getmtime(self.src)
        self.run_export()
        self.assertEqual(before, os.path.getmtime(self.src))


if __name__ == "__main__":
    unittest.main()
