# `forms.rs` and `action.rs`: what is left, and for whom

Read whole on `train/2` 38581dc10. About 1,060 lines; most of it is not the page builder's.

| Part | About | Whose | Can it move now |
|---|---|---|---|
| The rate limiter and most of the tests (`forms.rs`) | 250 | the server: ten files use it (sign-in, booking, MCP, files, plans) | yes, into its own server file under "Stays: server". A change of row, not a fall in what we carry: needs 5's word |
| Who is asking: `ClientKey` (`forms.rs`) | 45 | the server | with the limiter |
| The one visitor write path: `run`, `Outcome`, the address key (`action.rs`) | 330 | the server: a form block and a module page both go through it, as the anonymous visitor | stays. It is a security boundary, not drawing |
| Field codes to sentences: `FIELD_CODES`, `field_message`, `field_errors` | 40 | `karb-words`; booking calls them too | yes, moves only |
| The form's own questions: `questions_of`, their mark | 60 | the page builder: they read block properties | with the tree (engine-spec's D1) |
| What a buyer sends: `BUYER`, `admit` | 30 | the shop: three of its record types are named in the server | no. The shop must declare which of its forms are a buyer's; a kernel declaration, not a move |
| The block form's route and its notice pages: `submit`, `closed`, `too_many`, `sent` | 200 | the page builder | waits for `public.rs` and `render.rs` (r1) |

Two things seen, neither decided here:

- The server's `RateLimiter` and the kernel's `core::limits` both count a sliding window in memory. Making them one changes behaviour (keys are hashed in one, not the other): its own change, with its own tests.
- `SAYS_WHERE_FROM` names `lead` in the server, the same kind of line as `BUYER`.

**Proposed:** cell-spec takes the field sentences (moves only) after batch 3. The limiter's change of row if 5 says so. The rest waits as the table says.
