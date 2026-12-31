# Second session's run of train B's kernel repair (#1556), by k1

**The two lines.** k1 ran `f34ba46ea` (tree `6ee35c93`), debug build, against `dev` `86b9d4568`, on 31 December: the dropped-site test both ways, licences and journeys off and on, the refused sale, and 94,644 requests in four minutes.
**No finding:** the repair does what it says, every compared answer is the same as `dev`'s, and nothing was "locked" while the server ran.

| Point | Run | Found |
|---|---|---|
| 1. A dropped site is freed | `a_dropped_site_is_gone` at this commit, and with the repair taken back in my own copy | green; red without it ("something still holds the site") |
| 2. Off and on again, live | `pack apply` of the showcase with sample data, then over HTTP: licences off, on, journeys off, on; eight addresses each time; `dev` and B, with and without a price on licences | 96 of 96 answers equal to `dev`'s, body included. On again: the first answers are back, without a restart |
| 3. A module that isn't ready is not sold | `entitlement` (34), among them `a_module_that_could_not_be_filled_is_not_sold` and `what_reads_a_locked_module_is_not_sold_before_it`; `journeys_pages` (5); core `named_read` (13) | all green |
| 4. Requests at the same moment | licences priced, granted and switched off by hand, so that each request asks the weakly held gate; 12 at once, 240 s, six pages of journeys | 94,644 requests, none different; memory 121 MB at the end |

**One thing differs from the wording of the task, not from `dev`:** with licences switched off by hand, journeys' pages still answer (200), because journeys says `reads = ["licenses"]`. They do so on `dev` too. The named read gives nothing when licences is *locked*; that is `a_page_that_reads_a_locked_module_shows_none_of_it`, green.

**Not run:** a release build, the 22 parts, a sale over HTTP on the live server (only the tests), a grant that ends during the load, the memory numbers in the commit's text.
