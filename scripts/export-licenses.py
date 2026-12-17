#!/usr/bin/env python3
"""Exports the licence catalogue of rah-andaz to JSONL for `karb data import`.

Usage: export-licenses.py <rah-andaz.sqlite> <out.jsonl> [--batch 200]

Each output line is one `licenses.import` input: {"licenses": [...]}. The
source is opened read-only and only the licence tables are read. Standard
library only.
"""
import argparse
import json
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
        "SELECT kind, seq, label_fa, description_fa, amount FROM license_items"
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
        }
        for kind, seq, label, description, amount in rows
    ]


def licenses(db):
    rows = db.execute(
        "SELECT t.id, t.code, t.title_fa, t.official_title_fa, t.org1_name, f.sector,"
        " t.introduction_fa, t.guide_message_fa, t.receive_method,"
        " t.issue_duration, t.issue_duration_unit, t.validity, t.validity_unit,"
        " t.source_url, COALESCE(t.detail_retrieved_at, t.catalog_retrieved_at)"
        " FROM license_types t JOIN license_facts f ON f.license_id = t.id"
        " ORDER BY t.id"
    ).fetchall()
    for (id_, code, title, official, issuer, sector, intro, guide, receive,
         duration, duration_unit, validity, validity_unit, url, retrieved) in rows:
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
            "items": items_of(db, id_),
        }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("source")
    parser.add_argument("out")
    parser.add_argument("--batch", type=int, default=200)
    args = parser.parse_args(argv)
    if args.batch < 1:
        parser.error("--batch must be at least 1")
    uri = Path(args.source).resolve().as_uri() + "?mode=ro"
    db = sqlite3.connect(uri, uri=True)
    total = lines = 0
    batch = []
    with open(args.out, "w", encoding="utf-8") as out:
        def flush():
            nonlocal lines, batch
            if batch:
                out.write(json.dumps({"licenses": batch}, ensure_ascii=False) + "\n")
                lines += 1
                batch = []

        for lic in licenses(db):
            batch.append(lic)
            total += 1
            if len(batch) == args.batch:
                flush()
        flush()
    db.close()
    print(f"{total} licences in {lines} lines", file=sys.stderr)


if __name__ == "__main__":
    main()
