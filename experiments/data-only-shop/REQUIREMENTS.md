# A small shop with a warehouse: ten requirements and their tests

Written before anything was built. An invented shop, invented data. These are
this lane's own example (F's requirements replace them if they arrive).

Each requirement gets one of three answers, taken from a test:
**data** (done with the JSON definition alone), **Rust** (the mechanism exists,
but only from code; named with file and line), **none** (no mechanism).
The test drives a throwaway site through its API or its dashboard. No new code
in the kernel or the server.

| # | Requirement | Acceptance test (passes only if all of it holds) |
|---|-------------|--------------------------------------------------|
| 1 | Stock is kept per article and per place | Article and place are records; a stock row points at both; a row for an article or place that does not exist is refused; a second row for the same pair is refused. |
| 2 | A sale lowers stock | Recording a sale of 3, and nothing else, leaves the stock row 3 lower. |
| 3 | Stock cannot go below zero, also with two sales at the same moment | With 1 left, a change to -1 is refused; two writes from the same reading, sent together, give exactly one success; after many rounds no quantity is below zero and no success is lost. A sale that is refused for stock leaves no sale record. |
| 4 | A purchase raises stock | Recording a purchase of 5, and nothing else, leaves the stock row 5 higher. |
| 5 | A price in the site's own currency | A price is entered and listed as money in the currency the site is set to; a fraction or a negative price is refused. |
| 6 | A return | A return points at its sale, puts the goods back, and more than was sold (over all returns) is refused. |
| 7 | A low-stock warning | When a quantity reaches the article's minimum, the owner is told or sees a list of just those rows, without reading every row. |
| 8 | Who may correct a count, and the trace of it | A named role may correct a count, the seller may not; the log then holds who, when, the old number and the new one, and a reason is required. |
| 9 | A list and a form for each | Each record type has a menu entry, a list showing what a person needs (article, place, quantity) and a form that saves. |
| 10 | The same application for a second business in another language | The same definition, on a second site with another language and currency, shows its labels in that language. |
