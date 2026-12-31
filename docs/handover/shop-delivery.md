# `/shop/delivery`, `/shop/categories`, `/shop/requests` from their documents, switched off

Documents: `lib/screens/shop-delivery.json`, `shop-categories.json`. Both switches are off; the pages draw as before until `karb.screens.tree=1`.
The 8 tests of `routes/shop/delivery/delivery.test.ts` run twice, on the page and on its document; `lib/view/columns.test.ts` covers the pieces with an invented type.

## What a document can now say on `data-table`

`columns` (names and order), `emptyTitle`, `emptyText`, `offText`; child view-actions are row actions or the empty buttons. The words an assistant reads are in `crates/server/src/views/data-table.json`.

## What shows differently with a switch on (say it at the picture)

- Headings are the schema's: delivery «نام»، «هزینه»، «ترتیب»، «فعال است»; categories «نام دسته»، «ویژگی‌ها»، «منتشر شود»، «آخرین تغییر». The page says «نام روش», «وضعیت».
- `attributes` shows how many there are.
- A yes/no with no words of its own stays «بله / خیر».
- A long text (a `textarea` field) shows its start in a list, as the requests page does; its history keeps the whole.

## The shop fixture and the pictures

e51a57770 (`e2e/fixtures/shop.json` written from the module’s schemas) changes no picture: all 88 of `shop` and `shop-orders` are the same under the old fixture and the new, taken on one machine.
