# `/shop/delivery` from a document: pinned, drawn once, not switched

Today's page is pinned in `web/dashboard/src/routes/shop/delivery/delivery.test.ts` (8 tests; it must stay green, unchanged).
The document below was drawn once in its place on `ca430f633`: 4 of the 8 pass (title and read, open a row, new with the right, none without it). The page stays as it is.

## What the pieces lack (for cell-design)

1. `data-table` over `entities.list` cannot name its columns: the headings are the schema's («نام», «فعال است», not «نام روش», «وضعیت») and «آخرین تغییر» is added.
2. It writes values as stored: `x-money` as a bare number (no «ریال»), a switch as «بله»/«خیر» instead of «فعال»/«خاموش».
3. It takes no words for empty and off: no «روش ارسالی ندارید» with its first button, and a shop that is off shows the route's refusal.

Also seen, not tested: the row's pencil is drawn on a screen that is only read, where today it is an eye.

## The document (`lib/screens/shop-delivery.json` when the pieces can)

Words: `orders` = the shop's `ORDERS`, `guide` = `guideFor('/shop/delivery')`, `editRow` = `ORDERS.editMethod('{name}')`.

```json
{
  "shape": 1,
  "screen": "shop-delivery",
  "arguments": {},
  "root": {
    "id": "",
    "type": "view",
    "props": {},
    "children": [
      {
        "id": "head",
        "type": "view-head",
        "props": { "title": "text:orders.delivery", "description": "text:guide.why" },
        "children": [
          {
            "id": "new",
            "type": "view-action",
            "props": { "label": "text:orders.newMethod", "href": "/shop/delivery/new", "may": "shop_delivery_method:write", "icon": "plus" }
          }
        ]
      },
      {
        "id": "rows",
        "type": "data-table",
        "props": { "label": "text:orders.delivery", "pageSize": 25, "tools": false },
        "bind": { "from": "entities.list", "where": { "type": "shop_delivery_method" } },
        "children": [
          {
            "id": "edit",
            "type": "view-action",
            "props": { "label": "text:editRow", "href": "/shop/delivery/{{item.id}}", "icon": "pencil" }
          }
        ]
      }
    ]
  }
}
```
