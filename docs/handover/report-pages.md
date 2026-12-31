# The visitor-report pages on batch 3

For G, cell-spec and 13. The report frame (`claude/report-frame`, 8ecf38d8a, F2's yes) had not reached batch 3: it conflicted
with it. This branch is the two joined; no page's code is new here.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents with this branch, one line each over `ReportScreen` |
| paths | by hand, on the list of exceptions |
| places | by hand; needs a decision, below |

**The join.** `view-range.json` moved into `crates/views` with the others. The two other conflicts were counted numbers. They rise by
what the frame had recorded (`Raises:` lines in the merge): nothing new. `scripts/join-counts` still says RED for them, because it
looks for the reason in the frame's branch under the new row names.

**Old beside new.** pages, clicks and devices, each with data, empty and failed, at 360 and 1280, light and dark, in Persian: 36
pairs of pictures, no difference a person can see (33 the same to the pixel; three differ by at most a shade or so in a few dozen
pixels). There is no switch: these pages have one drawing, as on the frame's branch.

**places.** Its list is a `report-panel` like the others. Its map is not: no view node draws a map, and no other page has one. Two ways:

1. On the list of exceptions, beside `paths`. Nothing new.
2. A node `view-map`: a new public name, a definition of about 60 lines and its drawing in the shared code, for one page.

Proposed: 1, until a second page wants a map.
