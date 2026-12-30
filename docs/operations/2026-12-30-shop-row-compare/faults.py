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
elif which == 'G6':  # the check reads one page of a type and stops
    sub('crates/server/src/pack.rs', 'after = page["next"].as_str().map(str::to_owned);', 'after = page["next"].as_str().map(str::to_owned).filter(|_| false);')
elif which == 'G7':  # the check skips a module that is switched off
    sub('crates/server/src/pack.rs', '.flat_map(|m| m["entities"].as_array().into_iter().flatten())', '.filter(|m| m["enabled"] == true)\n        .flat_map(|m| m["entities"].as_array().into_iter().flatten())')
else:
    sys.exit('G1, G2, G3, G4, G6 or G7')
