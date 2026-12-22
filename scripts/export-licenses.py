#!/usr/bin/env python3
"""Exports the licence catalogue of rah-andaz to JSONL for `karb data import`.

Usage: export-licenses.py <rah-andaz.sqlite> <out.jsonl> [--batch 200] [--oracle <oracle.json>] [--no-derive]
                          [--sectors <rah-andaz>/src/lib/licenses/sectors.ts]

Each output line is one `licenses.import` input: {"licenses": [...]}. The
source is opened read-only and only the licence tables are read. Standard
library only.

v2 adds, per item, `gateway`, `mode` and `answered_by` and, per licence,
`receiver_types` (a blank one is null). `--oracle` also writes rah-andaz's own
derived values (families, base kit, authorities, applicant flags) as JSON, to
check KarBaft's derivation against; it is not imported. The last line also
carries `"derive": true`, so the import recomputes the base kit and families
once, after everything is loaded (`karb data import` runs only `*.import`
commands); `--no-derive` leaves it out.

v3 adds, per licence, `tags` (search looks in them) and, with `--sectors`, the
sectors' names on the last line (`"sectors": [{"slug", "name"}]`), read from
rah-andaz's own taxonomy file, so the finder shows «غذا و خوراکی» for `food`.
"""
import argparse
import json
import re
import sqlite3
import sys
from pathlib import Path


def clean(value):
    """A blank text is the same as a missing one."""
    if value is None:
        return None
    text = str(value).strip()
    return text or None


def joined(value, unit):
    value, unit = clean(value), clean(unit)
    if value is None:
        return None
    return f"{value} {unit}" if unit else value


def items_of(db, license_id):
    rows = db.execute(
        "SELECT kind, seq, label_fa, description_fa, amount, gateway, mode, answer_reference"
        " FROM license_items"
        " WHERE license_id = ? ORDER BY kind, seq",
        (license_id,),
    )
    return [
        {
            "kind": kind,
            "seq": seq,
            "label": label,
            "description": clean(description),
            "amount": clean(amount),
            "gateway": clean(gateway),
            "mode": clean(mode),
            "answered_by": clean(answer),
        }
        for kind, seq, label, description, amount, gateway, mode, answer in rows
    ]


def licenses(db):
    rows = db.execute(
        "SELECT t.id, t.code, t.title_fa, t.official_title_fa, t.org1_name, f.sector,"
        " t.introduction_fa, t.guide_message_fa, t.receive_method,"
        " t.issue_duration, t.issue_duration_unit, t.validity, t.validity_unit,"
        " t.source_url, COALESCE(t.detail_retrieved_at, t.catalog_retrieved_at),"
        " t.receiver_types, t.tags"
        " FROM license_types t JOIN license_facts f ON f.license_id = t.id"
        " ORDER BY t.id"
    ).fetchall()
    for (id_, code, title, official, issuer, sector, intro, guide, receive,
         duration, duration_unit, validity, validity_unit, url, retrieved,
         receiver_types, tags) in rows:
        yield {
            "id": str(id_),
            "code": clean(code),
            "title": title,
            "official_title": clean(official),
            "issuer": clean(issuer),
            "sector": sector,
            "introduction": clean(intro),
            "guide": clean(guide),
            "receive_method": clean(receive),
            "issue_duration": joined(duration, duration_unit),
            "validity": joined(validity, validity_unit),
            "source_url": url,
            "retrieved_at": retrieved,
            "receiver_types": clean(receiver_types),
            "tags": clean(tags),
            "items": items_of(db, id_),
        }


def sector_names(path):
    """The sectors of rah-andaz's taxonomy file as [{"slug", "name"}], plus `other`."""
    text = Path(path).read_text(encoding="utf-8")
    found = re.findall(r'slug:\s*"([a-z]+)",\s*name_fa:\s*"([^"]+)"', text)
    if not found:
        sys.exit(f"no sector found in {path}")
    names = [{"slug": slug, "name": name} for slug, name in found]
    if all(s["slug"] != "other" for s in names):
        names.append({"slug": "other", "name": "سایر"})
    return names


def oracle(db):
    """rah-andaz's own derived values, for parity checks (not imported)."""
    families = {}
    applicant = {}
    for id_, family, person, company, foreign in db.execute(
        "SELECT license_id, family_id, for_person, for_company, for_foreign"
        " FROM license_facts ORDER BY license_id"
    ):
        applicant[str(id_)] = [person, company, foreign]
        if family:
            families.setdefault(family, []).append(str(id_))
    return {
        "families": sorted(sorted(members) for members in families.values()),
        "base_kit": sorted(r[0] for r in db.execute(
            "SELECT label_fa FROM license_checks WHERE is_base_kit = 1")),
        "authorities": sorted(r[0] for r in db.execute(
            "SELECT name_fa FROM license_authorities")),
        "applicant": applicant,
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("source")
    parser.add_argument("out")
    parser.add_argument("--batch", type=int, default=200)
    parser.add_argument("--no-derive", action="store_true", help="do not ask the last line to derive")
    parser.add_argument("--oracle", help="also write rah-andaz's derived values here (JSON)")
    parser.add_argument("--sectors", help="rah-andaz's sectors.ts: the sector names go on the last line")
    args = parser.parse_args(argv)
    if args.batch < 1:
        parser.error("--batch must be at least 1")
    sectors = sector_names(args.sectors) if args.sectors else None
    uri = Path(args.source).resolve().as_uri() + "?mode=ro"
    db = sqlite3.connect(uri, uri=True)
    total = lines = 0
    batch = []
    pending = None  # the finished batch not yet written: the last one gets `derive`
    with open(args.out, "w", encoding="utf-8") as out:
        def write(licences, last):
            nonlocal lines
            record = {"licenses": licences}
            if last and sectors:
                record["sectors"] = sectors
            if last and not args.no_derive:
                record["derive"] = True
            out.write(json.dumps(record, ensure_ascii=False) + "\n")
            lines += 1

        def hand_over():
            nonlocal batch, pending
            if pending is not None:
                write(pending, False)
            pending, batch = batch, []

        for lic in licenses(db):
            batch.append(lic)
            total += 1
            if len(batch) == args.batch:
                hand_over()
        if batch:
            hand_over()
        if pending is not None:
            write(pending, True)
    if args.oracle:
        with open(args.oracle, "w", encoding="utf-8") as f:
            json.dump(oracle(db), f, ensure_ascii=False)
    db.close()
    print(f"{total} licences in {lines} lines", file=sys.stderr)


if __name__ == "__main__":
    main()
