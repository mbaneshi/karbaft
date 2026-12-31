# Row "Control room": what can leave, and what each block needs

Read, not built or run: `server/src/fleet/` (2,372 lines) and `server/src/api/fleet.rs` (244), read whole on `train/b2`
`f34ba46ea`; the sdk as it stands there. Counts include each file's own tests; "?" marks what I am unsure of.

**"About 1,500 lines without any door": true of the listed doors, not of "nothing is missing".** About 1,100 of them
open their own network connections, which no module does today, and three things below are on no list.

| Order | Lines (about) | Listed doors | There already | Still needs, not on the list |
|---|---|---|---|---|
| 1. settings, domain check, transport (`settings.rs`, `domain.rs`, `transport.rs`) | 690 | none | `m.settings` | a module may open the network (`transport.rs:106`, `domain.rs:161` `:176`); the host says at build whether this is a control room (`app.rs:981` registers the group only then); the host's types (`FleetHost`, `core/config`) |
| 2. demo door and its check (`demos.rs`) | 586 | none | an address: `private`, `leaves_site`, `Page`; `m.job`; the module's own reads | the same network (`demos.rs:126`); the sample's sentence and header (`:31`, F's small crate) |
| 3. status, usage, domain addresses (`api/fleet.rs`) | 210 | none | `Who::Person`, `Answer::Data`, the module's store | the host hands over the listed hosts, the silent-after time and the data folder (`api/fleet.rs:159` `:177` `:224`); "can this site send SMS" (`:237`) |
| 4. job follower and poller (`jobs.rs`, `poller.rs`) | 765 | **C** (`jobs.rs:494`: the set-up link must not lie in the outbox) | `m.job`, `m.on` | the product's name (`jobs.rs:488`); F's note: a status call may take 30 s and a lane runs one job at a time (`poller.rs:94`-`114`) |
| 5. check-in (`checkin.rs`, the rest) | 365 | **H** (`checkin.rs:153`), the signing key from the host (`:221`) | | replay cache, rate and command queue live in the program's memory, one per site (`checkin.rs:52`): the module must keep them the same way (?) |

**Gone from the server after:** step 1: 690 · 2: 1,276 · 3: 1,486 · 4: 2,251 · 5: 2,616.

**To decide before step 1:** may a module open network connections? If not, steps 1, 2 and 4 wait for doors nobody
has named (ask a host, look a name up, fetch a page), and what leaves early is about 330 lines: settings and the two
addresses that only read (?).

**Behaviour a move has to keep:** off the control room the three addresses and the check-in answer "not found" after
the session check; with the module off the demo door answers like any unknown address (`demos.rs:546`); the poller and
the check wait out maintenance (`poller.rs:94`, `demos.rs:517`), which I did not check a module job does.

**Module or shared program: module** (the module `fleet` already holds the records and commands). The host keeps: the
config section, the signing key's file, and the SMS provider.

**Decided** (F, `claude/f-answers`, 2026-12-31 04:00 UTC, part 2; passed on by 5): a module does not open the network,
and the kernel gets no new door for it, since there is one user. The traits `Transport` and `DemoProbe` and the pure work
go to the module `fleet`; `HttpTransport`, `HttpProbe`, `resolve` and `https_answers` become a crate in `providers`,
which the host hands over when it builds the module; without them the site is not a control room and answers "not found",
as today. A guard says no module has `reqwest` or a raw connection (none has today). Nothing is built now.

**Open, one point:** does a wait of 30 seconds on `Lane::Network` hold up the other jobs? To be measured before code.

## First step built (#1563, claude/row-fleet-network, 2c317a9eb)

The network versions are in `crates/providers/fleet_http`. **Differs from "Decided":** the traits and the offline domain
check are in a new crate `crates/fleet-net`, not in the module `fleet`: a provider depending on the module's crate, and
two more server lines naming it, turned the debt guard red. F's to accept or change. The guard "no module opens the
network" is in `crates/core/tests/architecture.rs`. No job moved, so the `Lane::Network` wait was not measured; it is
still owed before jobs move. Not run: the whole check, an image build.
