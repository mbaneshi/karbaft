#!/usr/bin/env python3
"""Plants one of the four faults in a checkout of the new program:
    faults.py <checkout> G1|G2|G3|G4      (undo: git -C <checkout> checkout -- .)
Each edit asserts that its text is there once, so a changed source says so."""
import sys
root, which = sys.argv[1:]
S = 'crates/modules/shop/src/'


def sub(path, old, new):
    p = f'{root}/{path}'
    s = open(p, encoding='utf-8').read()
    assert s.count(old) == 1, (path, old, s.count(old))
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))


if which == 'G1':  # a sixth type marked
    sub(S + 'order.rs', '))]\npub struct DeliveryMethod {', '))]\n#[schemars(extend("x-sample-text" = true))]\npub struct DeliveryMethod {')
elif which == 'G2':  # a step's key twice
    sub(S + 'owner.rs', 'step("first_product", own, "/shop/products/new"),\n', 'step("first_product", own, "/shop/products/new"),\n            step("first_product", own, "/shop/products/new"),\n')
elif which == 'G3':  # a state never reached
    sub(S + 'owner.rs', 'delivers && paid, missing)', 'delivers && paid && false, missing)')
elif which == 'G4':  # the check blind for one type
    sub(S + 'category.rs', '#[schemars(extend("x-sample-text" = true))]\npub struct Category', 'pub struct Category')
else:
    sys.exit('G1, G2, G3 or G4')
