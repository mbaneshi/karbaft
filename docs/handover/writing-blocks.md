# Writing from a screen document: the names, for F before the code

Two new node types. `action` is every button that does or opens something; where it
stands says how it is drawn. `notice` is a line the page says.

```json
{ "type": "page-head", "props": { "title": "text:categories" }, "children": [
  { "type": "action", "props": { "label": "text:newCategory", "open": "/shop/categories/new", "may": "shop_category:write" } } ] }

{ "type": "data-table", "bind": { "from": "shop.categories" }, "children": [
  { "type": "action", "props": { "label": "text:editCategory", "open": "/shop/categories/{{row.id}}" } } ] }

{ "type": "action", "props": { "label": "text:accept", "run": "<command>", "with": { "id": "{{row.id}}", "version": "{{row.version}}" }, "done": "text:accepted" } }

{ "type": "notice", "props": { "tone": "warning", "text": "text:shopOff", "when": "{{item.off}}" } }
```

| Question | Answer |
|---|---|
| Where it stands | child of `page-head`: a button in the head. Child of a list: a button on each row. |
| `open` or `run` | exactly one. `open` is an address of this dashboard, never another host. |
| Which row | `{{row.x}}` in `with` and `open`; `x` must be a field the read declares. |
| Form fields | the command's required inputs that `with` does not give, labelled from its schema. Any: the action opens a dialog. None: it does not. |
| Asked before | nothing in the document. The command's effect decides: outward, money and erases go through the door (`docs/door-asks.md`) in the same dialog. A document cannot switch that off. |
| Which commands | only one that has said its effect. A document naming one that has not is refused. |
| After | `done` is said, the read is read again. |
| Without the right | nothing is drawn: the command is not in the list the server gives this person; for `open`, `may` is not held. A read-only screen draws no `run` and no `may` action. |
| Errors | at its field by the problem's pointer; any other one as a line in the dialog, which stays open. Nothing is sent twice by itself. |

## The five first pages, as they are today

| Page | What it needs | What stops it now |
|---|---|---|
| `/shop/categories`, `/shop/delivery` | `open` in the head and on a row; `page-head` | named reads (modular) |
| `/shop/requests` | `open` on a row | named read (modular) |
| `/control` | a row `run` with a question before it | accepting is a route, not a command; it needs a command that says its effect |
| `/studio` | a head action with a dialog | creating builds a document from a template in the page; it needs a command, or the page stays by hand |

## For F

1. One `action` for head, row and dialog, or are three kinds wanted?
2. The question before `/control` accept: the door (the command says `outward`) rather than a `question` prop. Right?
3. `page-head` is a third node. Or should the head stay the route's, and take actions from the document?
