# Calling a site by code

A program calls a site with an access key. A person makes the key on the
dashboard's keys screen («دسترسی دستیارهای بیرونی», «کلید برای برنامه‌نویس»)
and chooses what it may do. The key is shown once.

The site must have the `mcp` module built in and switched on.

| Request | What it does |
|---|---|
| `GET /v1/api/openapi.json` | what this key may call, with every input (OpenAPI 3.1) |
| `POST /v1/api/commands/{name}` | runs one call; the body is its input |
| `GET /v1/api/proposals/{id}` | `waiting`, `accepted`, `refused` or `expired` |

- Every request carries `Authorization: Bearer <key>`.
- A read answers `200`. A change answers `202` and waits for the owner.
- A read returns published records only, and a part with no published state
  cannot be read at all, unless the maker ticked that the key also reads what
  is not published. Without it, asking for other rows answers `403`
  (`api.published_only`).
- Send `Idempotency-Key: <your own id>` with a change. The same key and body
  within 24 hours get the first answer again. A refused call is not
  remembered. A read ignores the header.
- At most 10 changes of one key wait for the owner at once, and 20 across all
  keys. Past that the answer is `429` (`api.too_many_waiting`) or a refusal
  saying the queue is full; the owner makes room by deciding in the inbox.
- Taking a key away stops it at once. Changes it already sent stay in the
  inbox until the owner accepts or refuses them.
- An update takes the record's `id`, the `version` you read and only the
  fields to change (`{"id": "…", "version": 3, "data": {"price_rial": 500000}}`).
  The other fields stay as they are; the answer's `kept` names those the key
  may not read. A field the key may not read is refused by name if sent. A
  record changed since that version answers `409`: read it again.
- Refusals are `application/problem+json` with a `code`.
- 120 calls a minute per key; `429` carries `Retry-After` in seconds.
- A key ends after 90 days, when it is revoked, or when its maker's password
  changes.

## curl

```bash
curl -sS https://example.com/v1/api/commands/shop_product.find \
  -H "Authorization: Bearer $KARB_KEY" \
  -H "Content-Type: application/json" \
  -d '{}'
```

## TypeScript

```ts
const res = await fetch('https://example.com/v1/api/commands/shop_product.find', {
	method: 'POST',
	headers: { Authorization: `Bearer ${process.env.KARB_KEY}`, 'Content-Type': 'application/json' },
	body: JSON.stringify({})
});
if (!res.ok) throw new Error((await res.json()).code);
console.log(await res.json());
```

## Python

```python
import json, os, urllib.request

req = urllib.request.Request(
    "https://example.com/v1/api/commands/shop_product.find",
    data=json.dumps({}).encode(),
    headers={"Authorization": f"Bearer {os.environ['KARB_KEY']}",
             "Content-Type": "application/json"},
)
with urllib.request.urlopen(req) as res:
    print(json.load(res))
```
