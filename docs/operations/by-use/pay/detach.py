#!/usr/bin/env python3
"""Lets a program leave out what a payment pays for: KARB_TRY_WITHOUT=purchases|wallet. Never to be pushed.

    detach.py <checkout>    changes its crates/server/src/pay.rs
"""
import re, sys
p = f"{sys.argv[1]}/crates/server/src/pay.rs"; s = open(p).read(); done = []
for what, call in (("wallet", "set_wallet"), ("purchases", "set_purchases")):
    s, n = re.subn(rf"^    (payments\.{call}\(.*?\);)$", rf'''    if std::env::var("KARB_TRY_WITHOUT").as_deref() != Ok("{what}") {{\n        \1\n    }}''', s, flags=re.M | re.S)
    if n: done.append(what)
open(p, "w").write(s); print("can be left out:", *done)
